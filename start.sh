#!/usr/bin/env bash
# Hai tab tmux: "server" chạy trực tiếp (Ctrl+C là tắt hẳn), "test" để mở trang và gõ lệnh.
cd "$(dirname "$(realpath "$0")")" || exit; S=voice-bridge; V=target/release/vbctl
cargo build --release --locked -q -p voice-bridge-engine || exit  # mã không đổi thì xong ngay
tmux has-session -t "=$S" 2>/dev/null || tmux new-session -d -s $S -n server -c "$PWD"
tab() { tmux list-windows -t "=$S" -F '#{window_name}' | grep -qx "$1"; }
tab server || tmux rename-window -t "=$S:" server
tab test || tmux new-window -d -t "=$S:" -n test -c "$PWD"
if $V status >/dev/null 2>&1; then echo "server đang chạy sẵn"
else tmux send-keys -t "=$S:server" C-u "cd '$PWD' && clear && VOICE_BRIDGE_EXT='$PWD/ext' $V serve" Enter; fi
for _ in $(seq 60); do $V status >/dev/null 2>&1 && break; sleep .25; done
tmux send-keys -t "=$S:test" C-u "cd '$PWD' && clear && $V open claude grok chatgpt gemini" Enter
[[ -t 1 && -z "$TMUX" ]] && exec tmux attach -t "=$S"
echo "xong: tmux attach -t $S"
