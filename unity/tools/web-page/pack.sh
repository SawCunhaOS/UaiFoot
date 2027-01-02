#!/usr/bin/env bash
# pack.sh [--no-offline] WEB_BUILD OUT [VERSION]: puts a Unity web build behind our own page, with names any host
# serves. --no-offline is the way out of a bad version: its sw.js drops what devices kept and turns itself off.
set -euo pipefail
offline=true
if [ "${1:-}" = --no-offline ]; then offline=false; shift; fi
here=$(cd "$(dirname "$0")" && pwd); build=$1; out=$2; version=${3:-}
rm -rf "$out"; mkdir -p "$out/Build" "$out/StreamingAssets/Video" "$out/icons"
cp "$here/index.html" "$here/offline.js" "$here/manifest.webmanifest" "$out/"
cp "$here/../../Assets/UaiFoot/Resources/UI16/logo.png" "$out/"
cp "$here/icon-192.png" "$here/icon-512.png" "$here/apple-touch-icon.png" "$out/icons/"
cp "$here/icon-maskable-512.png" "$out/icons/maskable-512.png"
cp "$build/Build/Web.loader.js" "$out/Build/"
# many hosts refuse unknown binaries: the script goes plain, the two big files as base64 text that the page decodes
gzip -dc < "$build/Build/Web.framework.js.unityweb" > "$out/Build/Web.framework.js"
base64 -w0 "$build/Build/Web.data.unityweb" > "$out/Build/Web.data.txt"
base64 -w0 "$build/Build/Web.wasm.unityweb" > "$out/Build/Web.wasm.txt"
cp "$build"/StreamingAssets/Video/*.mp4 "$out/StreamingAssets/Video/"
sed -i "s/const PACKED = { data: 1, wasm: 1 }/const PACKED = { data: $(stat -c %s "$out/Build/Web.data.txt"), wasm: $(stat -c %s "$out/Build/Web.wasm.txt") }/" "$out/index.html"

# with no version given, the content names itself
[ -n "$version" ] || version=$( (cd "$out" && find . -type f | LC_ALL=C sort | xargs sha256sum; cat "$here/sw.js") | sha256sum | cut -c1-8)
case $version in *[!A-Za-z0-9._-]*) echo "pack.sh: a version takes letters, digits, '.', '_' and '-'" >&2; exit 1 ;; esac
printf '%s' "$version" > "$out/version.txt"
sed -i "s/^const UAIFOOT_VERSION = .*/const UAIFOOT_VERSION = '$version';/; s/^const UAIFOOT_OFFLINE = .*/const UAIFOOT_OFFLINE = $offline;/" "$out/offline.js"

if $offline; then
  files=$(cd "$out" && find . -type f -printf '%P\n' | LC_ALL=C sort | while read -r f; do
    printf '{"url":"%s","size":%s,"hash":"%s"},' "$f" "$(stat -c %s "$f")" "$(sha256sum "$f" | cut -d' ' -f1)"
  done)
  build_id=$(printf '%s' "$files" | sha256sum | cut -c1-8)
  sed "s/^const VERSION = .*/const VERSION = '$version';/; s/^const BUILD = .*/const BUILD = '$build_id';/; s|^const FILES = .*|const FILES = [${files%,}];|" "$here/sw.js" > "$out/sw.js"
else
  cp "$here/sw-off.js" "$out/sw.js"
fi
echo "packed version $version into $out"
