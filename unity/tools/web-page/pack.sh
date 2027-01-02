#!/usr/bin/env bash
# pack.sh WEB_BUILD OUT: puts a Unity web build behind our own page, with names any host serves
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); build=$1; out=$2
rm -rf "$out"; mkdir -p "$out/Build" "$out/StreamingAssets/Video"
cp "$here/index.html" "$out/"
cp "$here/../../Assets/UaiFoot/Resources/UI16/logo.png" "$out/"
cp "$build/Build/Web.loader.js" "$out/Build/"
# many hosts refuse unknown binaries: the script goes plain, the two big files as base64 text that the page decodes
gzip -dc < "$build/Build/Web.framework.js.unityweb" > "$out/Build/Web.framework.js"
base64 -w0 "$build/Build/Web.data.unityweb" > "$out/Build/Web.data.txt"
base64 -w0 "$build/Build/Web.wasm.unityweb" > "$out/Build/Web.wasm.txt"
cp "$build"/StreamingAssets/Video/*.mp4 "$out/StreamingAssets/Video/"
sed -i "s/const PACKED = { data: 1, wasm: 1 }/const PACKED = { data: $(stat -c %s "$out/Build/Web.data.txt"), wasm: $(stat -c %s "$out/Build/Web.wasm.txt") }/" "$out/index.html"
