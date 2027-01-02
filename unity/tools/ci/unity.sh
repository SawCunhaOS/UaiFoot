#!/usr/bin/env bash
# Unity on a build server, using only what Unity itself publishes: no third party sees the account.
#   unity.sh install [webgl] [windows]   downloads the project's editor version and modules
#   unity.sh activate                    Personal license; reads UNITY_EMAIL and UNITY_PASSWORD
#   unity.sh run NAME ARGS...            runs the editor in batch mode; log in unity/Builds/Logs/NAME.log
set -euo pipefail

project=$(cd "$(dirname "$0")/../.." && pwd)
home=${UNITY_HOME:-$HOME/unity-editor}
read -r version revision < <(sed -n 's/^m_EditorVersionWithRevision: \(.*\) (\(.*\))$/\1 \2/p' "$project/ProjectSettings/ProjectVersion.txt")

# Address and md5 as listed by Unity's release service. $1: module id, or "editor"
release() {
  curl -fsSL --retry 5 "https://services.api.unity.com/unity/editor/release/v1/releases?limit=1&version=$version" |
    python3 -c '
import base64, json, sys
release = json.load(sys.stdin)["results"][0]
assert release["version"] == sys.argv[2] and release["shortRevision"] == sys.argv[3], "unexpected release"
editor = next(d for d in release["downloads"] if d["platform"] == "LINUX" and d["architecture"] == "X86_64")
item = editor if sys.argv[1] == "editor" else next(m for m in editor["modules"] if m["id"] == sys.argv[1])
assert item["url"].startswith("https://download.unity3d.com/")
print(item["url"], base64.b64decode(item["integrity"].split("-", 1)[1]).hex())' "$1" "$version" "$revision"
}

download() { # MODULE FILE
  local found url md5
  found=$(release "$1")
  read -r url md5 <<<"$found"
  curl -fsSL --retry 5 --retry-all-errors "$url" -o "$2"
  echo "$md5  $2" | md5sum -c -
}

install_editor() {
  sudo apt-get update -qq
  sudo apt-get install -y -qq --no-install-recommends \
    xvfb libglu1-mesa libgl1-mesa-dri libglx-mesa0 cpio 7zip >/dev/null
  mkdir -p "$home"
  local file=$RUNNER_TEMP/unity-download pkg=$RUNNER_TEMP/pkg engines=$home/Editor/Data/PlaybackEngines module
  download editor "$file"
  tar -xJf "$file" -C "$home"
  rm "$file"
  for module in "$@"; do
    case $module in
      webgl)
        download webgl "$file"
        tar -xJf "$file" -C "$home"
        ;;
      windows)
        # only published as a macOS package: a cpio archive, which some versions of 7z also unzip
        download windows-mono "$file"
        mkdir -p "$pkg" "$engines/WindowsStandaloneSupport"
        (cd "$pkg" && 7z x -y "$file" </dev/null >/dev/null)
        local payload
        payload=$(find "$pkg" -name 'Payload*' -type f -print -quit)
        if [ "$(head -c 2 "$payload" | od -An -tx1 | tr -d ' ')" = 1f8b ]; then
          gzip -dc "$payload" >"$pkg/plain" && payload=$pkg/plain
        fi
        (cd "$engines/WindowsStandaloneSupport" && cpio -id --quiet <"$payload")
        ;;
      *)
        echo "unknown module: $module" >&2
        return 2
        ;;
    esac
    rm -rf "$file" "$pkg"
  done
  ls "$engines"
}

activate() {
  local client
  client=$(find "$home/Editor/Data/Resources/Licensing" -name Unity.Licensing.Client -type f -print -quit)
  [ -n "$client" ] || { echo "::error::Unity.Licensing.Client not found"; return 1; }
  chmod +x "$client"
  "$client" --activate-ulf --include-personal --username "$UNITY_EMAIL" --password "$UNITY_PASSWORD"
  "$client" --showEntitlements
}

run() {
  local name=$1 status=0 log
  shift
  log=$project/Builds/Logs/$name.log
  mkdir -p "$(dirname "$log")"
  "$home/Editor/Unity" -batchmode -nographics -projectPath "$project" -logFile "$log" "$@" || status=$?
  grep -E "error CS|warning CS|Exception|^Error|Build Finished|UaiFoot:" "$log" | sort -u | head -60 || true
  [ $status -eq 0 ] || { echo "::error::Unity ($name) exited with $status"; tail -60 "$log"; }
  return $status
}

command=${1:-help}
shift || true
case $command in
  install) install_editor "$@" ;;
  activate) activate ;;
  run) run "$@" ;;
  *) sed -n '2,5p' "$0"; exit 2 ;;
esac
