#!/usr/bin/env bash
# pack.sh WEB_BUILD OUT: puts a Unity web build behind our own page, with names any host serves
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); build=$1; out=$2
rm -rf "$out"; mkdir -p "$out/Build" "$out/StreamingAssets/Video"
cp "$here/index.html" "$out/"
cp "$here/../../Assets/UaiFoot/Resources/UI16/logo.png" "$out/"
cp "$build/Build/Web.loader.js" "$out/Build/"
cp "$build/Build/Web.data.unityweb" "$out/Build/Web.data.bin"
cp "$build/Build/Web.framework.js.unityweb" "$out/Build/Web.framework.bin"
cp "$build/Build/Web.wasm.unityweb" "$out/Build/Web.wasm.bin"
cp "$build"/StreamingAssets/Video/*.mp4 "$out/StreamingAssets/Video/"
