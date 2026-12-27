#!/bin/bash
# Cài lại rồi gỡ gói trong lúc ứng dụng đang chạy. CHỈ chạy trong máy dùng một lần: nó gọi pacman bằng root và gỡ gói thật.
#   packaging/arch/test-lifecycle.sh <tệp gói> <tài khoản thường>
set -euo pipefail
package=$1 user=$2
[[ ${CI:-} == true && $EUID == 0 ]] || { echo 'chỉ chạy trong CI, bằng root' >&2; exit 2; }

home=$(getent passwd "$user" | cut -d: -f6)
kept=("$home/.local/state/voice-bridge/history" "$home/.config/voice-bridge")
run=$(mktemp -d)
chown "$user" "$run"
as_user() {
  sudo -u "$user" --set-home env XDG_RUNTIME_DIR="$run" DISPLAY=:9 GDK_BACKEND=x11 VOICE_BRIDGE_SITES= VOICE_BRIDGE_TALK_KEY= \
    VOICE_BRIDGE_UPDATES= "$@"
}
until_true() { # <mô tả> <lệnh...>
  local what=$1
  shift
  for _ in {1..150}; do
    "$@" >/dev/null 2>&1 && return 0
    sleep 0.1
  done
  echo "HỎNG: $what" >&2
  exit 1
}
app() { pgrep -u "$user" -x voice-bridge; }
gone() { ! app; }
contents() { find "${kept[@]}" -type f -not -name '*-wal' -not -name '*-shm' -printf '%p %s\n' | sort; }

as_user mkdir -p "$home/.config/voice-bridge"
echo '{"language": "vi"}' | as_user tee "$home/.config/voice-bridge/settings.json" >/dev/null
as_user Xvfb :9 >/dev/null 2>&1 &
until_true 'màn hình ảo không lên' test -S /tmp/.X11-unix/X9
as_user dbus-run-session voice-bridge &
until_true 'ứng dụng không chạy' as_user vbctl status
until_true 'không tạo kho lịch sử' test -f "${kept[0]}/history.db"
started=$(app)
before=$(contents)
echo "$before"

echo '== cài đè bản mới khi đang chạy: không được tắt ngang'
pacman -U --noconfirm "$package" | tee /tmp/upgrade.log
grep -q 'open it again' /tmp/upgrade.log
[[ $(app) == "$started" ]]
as_user vbctl status >/dev/null

echo '== gỡ khi đang chạy: tự tắt gọn, lịch sử và cài đặt còn nguyên'
pacman -R --noconfirm voice-bridge | tee /tmp/remove.log
grep -q 'were kept' /tmp/remove.log
until_true 'ứng dụng vẫn chạy sau khi gỡ' gone
[[ ! -e $run/webstt.sock ]]
[[ ! -e /usr/bin/voice-bridge && ! -e /usr/bin/vbctl ]]
[[ $(contents) == "$before" ]]
echo 'đạt'
