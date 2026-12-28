#!/bin/bash
# Ghép tiện ích GNOME Shell thành hai bản, vì GNOME đổi cách nạp mã ở bản 45: gnome/build.sh [thư mục ra]
set -euo pipefail
here=$(dirname "$0")
out=$(realpath -m "${1:-$here/../target/gnome}") # tính trước khi đổi thư mục, đường dẫn tương đối là theo nơi gọi
cd "$here"

make() { # <uuid> <kiểu> <các bản GNOME>
  mkdir -p "$out/$1"
  cat "head-$2.js" core.js "tail-$2.js" >"$out/$1/extension.js"
  cat >"$out/$1/metadata.json" <<JSON
{
  "uuid": "$1",
  "name": "Voice bridge",
  "description": "Talk key, pasting and hidden chat windows for the Voice bridge app.",
  "shell-version": [$3],
  "url": "https://github.com/Lam-Hung-ai/voice-bridge",
  "session-modes": ["user", "unlock-dialog"]
}
JSON
}

make voice-bridge@lam-hung-ai.github.io esm '"45", "46", "47", "48", "49", "50", "51"'
make voice-bridge-legacy@lam-hung-ai.github.io legacy '"42", "43", "44"'
