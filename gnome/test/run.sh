#!/bin/bash
# Chạy một bài thử trên GNOME Shell thật, không màn hình, trong container hay máy CI Ubuntu:
#   gnome/test/run.sh <thư mục tiện ích đã dựng> [bài.py]   tiện ích nạp như của người dùng và bật sẵn (probe.py)
#   gnome/test/run.sh --installed gnome/test/e2e.py         tiện ích của gói .deb đã cài, chưa bật: ứng dụng phải tự bật
# Phiên riêng hoàn toàn: thư mục nhà tạm, D-Bus riêng, màn hình ảo 1280x800.
set -euo pipefail
extensions=
if [[ $1 != --installed ]]; then extensions=$(realpath "$1"); fi
probe=$(realpath "${2:-$(dirname "$0")/probe.py}")
shift $(($# > 1 ? 2 : 1))

work=$(mktemp -d)
export HOME=$work/home XDG_RUNTIME_DIR=$work/run XDG_CURRENT_DESKTOP=ubuntu:GNOME XDG_SESSION_TYPE=wayland
export WAYLAND_DISPLAY=wayland-test LIBGL_ALWAYS_SOFTWARE=1 GSETTINGS_BACKEND=keyfile NO_AT_BRIDGE=1
export WORK=$work EXTENSIONS=$extensions PROBE=$probe
mkdir -p "$HOME/.local/share/gnome-shell" "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
[[ -z $extensions ]] || cp -R "$extensions" "$HOME/.local/share/gnome-shell/extensions"

# logind giả trên một bus "hệ thống" riêng: gnome-shell không khởi động được nếu không có nó, và container thì không có.
cat >"$work/session.sh" <<'SESSION'
set -euo pipefail
dbus-daemon --session --address="unix:path=$XDG_RUNTIME_DIR/system" --nofork --nopidfile >"$WORK/system.log" 2>&1 &
system=$!
export DBUS_SYSTEM_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/system
sleep 0.5
python3 -m dbusmock --system --template logind >"$WORK/logind.log" 2>&1 &
logind=$!
sleep 1
major=$(gnome-shell --version | grep -oE '[0-9]+' | head -1)
uuid=voice-bridge@lam-hung-ai.github.io
if ((major < 45)); then uuid=voice-bridge-legacy@lam-hung-ai.github.io; fi
[[ -z $EXTENSIONS ]] || gsettings set org.gnome.shell enabled-extensions "['$uuid']"
gsettings set org.gnome.shell disable-user-extensions false
gsettings set org.gnome.shell welcome-dialog-last-shown-version '999' || true
pipewire >"$WORK/pipewire.log" 2>&1 &
pipewire=$!
VOICE_BRIDGE_TRUSTED=$(readlink -f "$(command -v python3)") gnome-shell --headless --wayland --no-x11 \
  --virtual-monitor 1280x800 --wayland-display "$WAYLAND_DISPLAY" >"$WORK/shell.log" 2>&1 &
shell=$!
status=0
timeout 280 python3 "$PROBE" "$@" || status=$?
kill $shell $pipewire $logind $system 2>/dev/null || true
wait $shell 2>/dev/null || true
if ((status != 0)); then
  echo "--- gnome-shell"
  grep -v '^$' "$WORK/shell.log" | tail -40
fi
exit $status
SESSION
dbus-run-session -- bash "$work/session.sh" "$@"
