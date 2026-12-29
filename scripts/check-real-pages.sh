#!/bin/bash
# Xem bốn trang chat thật còn dùng được không, để biết sớm khi một trang đổi giao diện (RR-06).
#   scripts/check-real-pages.sh [tệp âm thanh]
# Không có tệp âm thanh: chỉ xem trang còn nút đọc chính tả không. Có tệp: phát nó vào từng trang và đòi phải ra chữ; dùng câu do bạn
# tự thu, vì nó được gửi tới các trang đó. Không gửi tin nhắn nào, và bỏ qua lần này nếu bạn đang nói.
# Cần engine đang chạy. Đổi trình duyệt, tài khoản: VOICE_BRIDGE_BROWSER, VOICE_BRIDGE_PROFILE. Mã thoát: 0 đạt, 1 có trang hỏng, 75 để lần sau.
set -euo pipefail

audio=${1:-}
vbctl=${VBCTL:-vbctl}
results=${XDG_STATE_HOME:-$HOME/.local/state}/voice-bridge/page-checks.jsonl
declare -A hosts=([claude]=claude.ai [grok]=grok.com [chatgpt]=chatgpt.com [gemini]=gemini.google.com)

later() {
  echo "$1, để lần sau"
  exit 75
}
status() { "$vbctl" status 2>/dev/null; }
is_busy() { jq -e '.recording or .processing' >/dev/null <<<"$1"; }

before=$(status) || later 'engine chưa chạy'
is_busy "$before" && later 'bạn đang nói'
mkdir -p "$(dirname "$results")"

opened=()
trap '[[ ${#opened[@]} == 0 ]] || "$vbctl" close "${opened[@]}" >/dev/null 2>&1 || true' EXIT

broken=()
for site in claude grok chatgpt gemini; do
  host=${hosts[$site]}
  if ! jq -e --arg h "$host" '.tab[$h]' >/dev/null <<<"$before"; then
    opened+=("$site")
    "$vbctl" open "$site" >/dev/null 2>&1 || true # không mở được thì phần xem trang ở dưới sẽ thấy
  fi
  now=$(status) || later 'engine vừa tắt'
  is_busy "$now" && later 'bạn đang nói'
  page=$(jq -c --arg h "$host" '.tab[$h] // {}' <<<"$now")
  if jq -e '.start' >/dev/null <<<"$page"; then
    state=ready
    # Chữ không được in ra hay ghi lại, chỉ đếm.
    if [[ $audio ]]; then
      characters=$("$vbctl" file "$audio" "$site" 2>/dev/null | tr -d '[:space:]' | wc -m) || true
      ((characters > 0)) || state=noText
    fi
  elif jq -e '.signIn' >/dev/null <<<"$page"; then
    state=needsSignIn # không phải trang hỏng, nhưng cũng không kiểm được gì
  elif [[ $page == '{}' ]]; then
    state=notOpened
  else
    state=noDictation
  fi
  printf '%-8s %s\n' "$site" "$state"
  jq -cn --arg at "$(date -Is)" --arg site "$site" --arg state "$state" --argjson spoke "$([[ $audio ]] && echo true || echo false)" \
    '{$at, $site, $state, $spoke}' >>"$results"
  [[ $state == ready || $state == needsSignIn ]] || broken+=("$site: $state")
done

if [[ ${#broken[@]} -gt 0 ]]; then
  notify-send -a 'Voice bridge' 'Trang chat có thể đã đổi giao diện' "$(printf '%s\n' "${broken[@]}")" 2>/dev/null || true
  exit 1
fi
