#!/usr/bin/env bash
# Đóng gói ext/ để nộp Chrome Web Store: target/extension/voice-bridge-<phiên bản>.zip. Cần jq và zip.
set -euo pipefail
cd "$(dirname "$(realpath "$0")")/.."
version=$(jq -r .version ext/manifest.json)
out=$PWD/target/extension/voice-bridge-$version.zip
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp -r ext/. "$tmp"
# Store tự gắn khóa của nó và có thể từ chối gói còn trường này.
jq 'del(.key)' ext/manifest.json >"$tmp/manifest.json"
mkdir -p "$(dirname "$out")"
rm -f "$out"
(cd "$tmp" && zip -qrX "$out" .)
unzip -l "$out"
echo "$out"
