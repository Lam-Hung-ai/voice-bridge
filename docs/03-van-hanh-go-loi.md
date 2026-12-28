# Vận hành và gỡ lỗi

## 1. Cài trên máy mới

**Cần có:** `cargo` (rustup), PipeWire (`pw-record`), `pactl`, `tmux`, `wl-clipboard`, `notify-send`, `gdbus`, Google Chrome, Hyprland bản dùng cấu hình Lua (đã chạy trên 0.57.2, Omarchy; bản khác chưa thử). Lệnh `file` và `trace` cần thêm `ffmpeg`.
Chạy kiểm thử cần thêm `ffmpeg`, `chromium`, `Xvfb`, `wireplumber`, `pipewire-pulse`, `pw-cat`, `pw-link`, `pw-cli`. Bản Python dự phòng cần [`uv`](https://docs.astral.sh/uv/), `setpriv`, `ffmpeg`, `pw-cat`, `pw-link`, `pw-cli`.

Trong tài liệu này, `vbctl` là `target/release/vbctl`. Đặt sẵn cho gọn: `alias vbctl=$PWD/target/release/vbctl`.

1. **Extension**: `chrome://extensions` → bật **Developer mode** và để nguyên → **Load unpacked** → chọn `ext/`. ID phải là `amhcioodpgpempepjkchdoaodfhaedjg`. Chỉ cần nạp ở **một** profile, là profile đã đăng nhập các trang.
2. **Quyền micro**: mở từng trang một lần, bấm nút đọc chính tả, chọn Cho phép.
3. **Phím tắt**: dùng ứng dụng desktop thì **bỏ qua bước này**, ứng dụng tự nhận `F9` (chỉ cần dòng `hl.monitor`). Chỉ dùng `vbctl` thì cũng vậy, `vbctl serve` tự nhận phím. Muốn tự gán phím trong Hyprland thì thêm vào `~/.config/hypr/bindings.lua` rồi chạy `hyprctl reload` và `hyprctl configerrors`. Sửa đường dẫn cho đúng:
   ```lua
   local Voice bridge = os.getenv("HOME") .. "/code/voice-bridge/target/release/vbctl"
   o.bind_hold("F9", "Dictate with web chat (hold)", Voice bridge .. " press", "Insert dictated text", Voice bridge .. " release")
   hl.monitor({ output = "VOICE-BRIDGE", mode = "1280x800@15", position = "-20000x-20000", scale = 1 })
   ```
   `o.bind_hold` là hàm của Omarchy. Hyprland thường thì dùng hai bind riêng cho lúc nhấn và lúc nhả.
   Dòng `hl.monitor` bắt buộc nếu dùng Gemini: thiếu nó, mỗi lần nạp lại cấu hình, màn hình ảo bị kéo về sát màn hình thật.
4. `./start.sh` (lần đầu cần `cargo` để dựng `vbctl`; chưa chạy lần nào thì phím F9 chưa có gì để gọi)

### Quay về bản Python dự phòng
1. Trong `bindings.lua`, đổi `target/release/vbctl` thành `voice_bridge.py`, rồi `hyprctl reload`.
2. Trong tab `server`: `Ctrl+C`, rồi `./voice_bridge.py serve`.

Hai bản cùng lệnh, cùng socket và cùng cổng: mỗi lúc chỉ chạy được một server. **Phải đổi cả phím lẫn server cùng lúc**: từ 27/12/2026 khóa JSON hai bản khác tên, nên lệnh của bản này không dùng được với server của bản kia. Với extension từ 0.27.0, bản Python vẫn đọc chính tả được nhưng `voice_bridge.py stats` trống hai cột của trang. Bản Python đưa âm thanh qua micro ảo, và in câu đã nói ra màn hình server.

Về lại bản Rust: đổi dòng đó lại, `hyprctl reload`, `Ctrl+C` trong tab `server`, rồi `./start.sh`.

## 2. Dùng hằng ngày

`./start.sh` dựng `vbctl` nếu mã đã đổi, rồi mở tmux `voice-bridge`: tab `server` chạy trước mắt (`Ctrl+C` là tắt hẳn), tab `test` mở bốn trang và để gõ lệnh.

| Ký hiệu trong tab server | Nghĩa |
|---|---|
| `· đang nghe` | Đã nhấn phím |
| `· claude.ai  0.64 giây  91 ký tự` | Trang trả chữ, thời gian từ lúc nhả phím. Không hiện câu đã nói |
| `· …` khác | Thông tin: gửi phím, nạp lại tiện ích, tải lại trang |
| `! …` | Có vấn đề, thường đã tự xử lý bằng cách thử lại |

### Bằng ứng dụng desktop, không cần tmux
Mở ứng dụng là engine chạy bên trong nó, và Claude, Grok tự mở ở cửa sổ ẩn.

**Phím.** Giữ `F9` để nói, nhả là ra chữ. Chạm hai lần để nói rảnh tay, chạm nữa để dừng. `Esc` khi đang nghe là hủy.
- `bindings.lua` còn dòng gán `F9` cho `vbctl` thì ứng dụng **không giành phím**, và nói rõ điều đó trong cửa sổ của nó. Cách đó vẫn nói được, kể cả chạm hai lần, nếu `vbctl` được dựng từ sprint 3 trở đi. Xóa dòng `o.bind_hold("F9", …)` là ứng dụng tự nhận phím ngay, không phải mở lại.
- Đổi phím, chọn micro, đổi chỗ khung nổi: phần Cài đặt trong cửa sổ của ứng dụng, có tác dụng ngay. Ở đó có ô "Nói thử".
- Phím bị ứng dụng khác chiếm: dùng "Nói rảnh tay / Dừng" ở khay, hoặc gán một phím bất kỳ cho `vbctl toggle`.

**Khung nổi** ở giữa cạnh dưới: sóng âm chỉ nhảy khi micro có tiếng. Vừa hủy thì có "Hoàn tác", lỗi thì có "Thử lại", đều không phải nói lại. "Chữ đã nằm trong clipboard" nghĩa là cửa sổ đã đổi, màn hình đang khóa, hoặc không có ô nào nhận chữ.

- **Đóng cửa sổ thì ứng dụng vẫn chạy.** Muốn tắt hẳn: biểu tượng ở khay → Thoát; micro và các cửa sổ chat đóng theo.
- **Khởi động cùng máy:** bật ở menu khay.
- **`vbctl` mà F9 gọi nên cùng bản với ứng dụng.** Bản dựng trước sprint 3 vẫn nhấn, nhả và dán được, và khung nổi vẫn hiện, nhưng không có chạm hai lần; bản dựng trước ngày 27/12/2026 còn không báo "có thể thiếu chữ", và `toggle`, `stats` không đọc được khóa mới. Dựng lại: `cargo build --release -p voice-bridge-engine` ở thư mục mà F9 trỏ tới.
- `vbctl serve` đang chạy thì ứng dụng dùng cái đó. Tắt nó đi (`Ctrl+C` trong tab `server`) thì khoảng một giây sau ứng dụng thay chỗ.
- Nhật ký ở `~/.local/state/voice-bridge/logs/voice-bridge.log`.

### Kiểm trang thật mỗi ngày
`scripts/check-real-pages.sh` mở bốn trang chat bằng tài khoản của bạn, xem còn nút đọc chính tả không, rồi đóng lại đúng những trang nó đã mở. Trang hỏng thì có thông báo. Không gửi tin nhắn; bạn đang nói thì nó bỏ qua lần đó. Kết quả ghi vào `~/.local/state/voice-bridge/page-checks.jsonl`, không có nội dung nói.

Thêm một tệp âm thanh thì nó còn phát tệp đó vào từng trang và đòi phải ra chữ: `scripts/check-real-pages.sh ~/cau-thu.m4a`. Cách này chắc hơn, nhưng mỗi lần chạy có thêm vài câu trong lịch sử, và trang chat nhận tệp đó nên dùng câu bạn tự thu.

Cho chạy mỗi ngày bằng systemd:
```bash
mkdir -p ~/.config/systemd/user
cat > ~/.config/systemd/user/voice-bridge-pages.service <<UNIT
[Service]
Type=oneshot
Environment=VBCTL=$PWD/target/release/vbctl
ExecStart=$PWD/scripts/check-real-pages.sh
SuccessExitStatus=75
UNIT
cat > ~/.config/systemd/user/voice-bridge-pages.timer <<'UNIT'
[Timer]
OnCalendar=12:30
Persistent=true
[Install]
WantedBy=timers.target
UNIT
systemctl --user enable --now voice-bridge-pages.timer
```
Tắt: `systemctl --user disable --now voice-bridge-pages.timer`.

## 3. Quy trình khi hỏng

```
Không ra chữ
 ├─ tab server có dòng "!" ? ── đọc bảng dưới
 ├─ vbctl status          ── trang có "start" chưa? "mic": "granted"?
 ├─ vbctl inspect <trang> ── có thấy đúng ô nhập và nút không?
 └─ vbctl trace mau.m4a <trang> ── xem diễn biến trong tab server
```

| Thông báo | Nguyên nhân thường gặp | Xử lý |
|---|---|---|
| `tiện ích chưa kết nối` | Chưa nạp, Developer mode bị tắt, Chrome chưa mở | Kiểm tra `chrome://extensions` |
| `chưa mở tab …` | Chưa `open` | `open <trang>` |
| `trang chat đang đòi đăng nhập` | Chưa đăng nhập, hoặc đăng nhập đã hết hạn | Nút "Đăng nhập" ở dòng của trang đó trong ứng dụng, hoặc `VOICE_BRIDGE_VISIBLE=1 vbctl open <trang>` |
| `bỏ qua một trang không phải do ứng dụng mở` | Tab có `#voice-bridge` nhưng do người mở tay, hoặc do engine bản trước mở | Đóng tab đó rồi `vbctl open <trang>`. Engine chỉ nhận trang mang đúng mã nó vừa sinh ra |
| `không chắc nút mic nào. Các nút: …` | Trang đổi giao diện hoặc ngôn ngữ | Xem danh sách nút, thử nhãn mới bằng `VOICE_BRIDGE_WORDS`, được thì thêm vào `crates/core/src/words.rs`; hoặc `learn <trang>` |
| `đã bấm nhưng trang không mở micro` | Cửa sổ không được vẽ, hộp thoại che, chưa cấp quyền | Xem `framesPerSecond` trong `inspect`; cân nhắc xếp trang vào loại cần được vẽ (`NEEDS_FRAMES`) |
| `không thấy ô nhập` | Hết đăng nhập, hộp thoại che | Mở cửa sổ ra xem |
| `trang không trả chữ nào` | Nói quá nhỏ, máy chủ trang trả trống | Thường tự chuyển trang |
| `nghi thiếu chữ` | Trang trả cụt, hay gặp ở Gemini | Tự chuyển trang |
| `không có micro nào đang cắm` | Cổng báo chưa cắm | `pactl list sources` |
| `micro đã chọn không cắm, dùng micro mặc định` | Micro chọn trong cài đặt đang rút ra | Cắm lại, hoặc chọn cái khác trong Cài đặt |
| `không mở được micro` | PipeWire lỗi | `systemctl --user restart pipewire wireplumber` |
| `tiện ích Chrome quá cũ so với ứng dụng` | Extension và engine lệch giao thức | Nạp lại extension ở `chrome://extensions`. Lên 0.28.0 từ bản cũ: chạy `vbctl close` bằng bản cũ **trước**, vì engine mới không nhận các cửa sổ cũ và cũng không đóng chúng |
| `ứng dụng quá cũ so với tiện ích Chrome` | Extension đã tự cập nhật, ứng dụng thì chưa | Cập nhật ứng dụng; khi phát triển thì `Ctrl+C` rồi `./start.sh` |
| `không nối được vào micro ảo` (chỉ bản Python) | PipeWire lỗi | Như trên |
| `voice-bridge đang chạy rồi` | Đã có server khác | Dùng cái đang chạy hoặc tắt nó |

**Mất câu vừa nói:** `vbctl retry [trang]` phát lại câu gần nhất. Câu cũ hơn, hoặc engine đã tắt: `vbctl history` để xem mã, rồi `vbctl history retry <mã>`. Bản thu giữ 1 ngày, chữ giữ 14 ngày.

**Chữ gõ dở trong ô chat bị dọn mất:** nó nằm trong `vbctl history`, dòng `[nháp ở …]`.

**Không lưu được lịch sử:** lý do nằm trong nhật ký, dòng `không ghi lịch sử được`. Hay gặp là đĩa đầy hoặc thư mục `~/.local/state/voice-bridge/history` đổi quyền. Sửa xong thì câu sau tự lưu lại, không phải khởi động lại.

**Muốn xóa hết:** đặt `"keepHistory": "nothing"` trong `~/.config/voice-bridge/settings.json` rồi mở lại ứng dụng.

### Đọc `trace`
Mỗi dòng là một lần trạng thái đổi: `mic` (micro mở), `nghi` (trang đã nghỉ), `bd` (nút bắt đầu đang thấy), `xin` (trang đã gọi `getUserMedia`), `noi` (hộp thoại, thông báo), `sk` (sự kiện và lệnh gọi, `(giả)` là do mã tạo), `o` (các ô nhập), `nut` (các nút). Ở `o`: `*` ô đang dùng, `^` nằm trên cùng, `(inert)` bị khóa, `(ẩn)` không thấy.

**`trace` và thư mục `history` chứa nội dung bạn nói hoặc bản nháp**, đừng gửi cho người khác khi chưa xem.

## 4. Sửa mã

| Sửa gì | Cần làm |
|---|---|
| `ext/*` | **Tăng `version`** trong `manifest.json`, khởi động lại server. Extension và tab tự nạp lại sau khoảng 7 giây |
| `crates/*` | `Ctrl+C` rồi `./start.sh` |
| `daemon.py`, `voice_bridge.py` | Chỉ là dự phòng, sửa hành vi thì sửa ở `crates/` |

Trình tự kiểm tra:
1. `cargo e2e`. Chỉ sửa một phần thì gọi đúng nhóm liên quan cho nhanh, xem `cargo e2e --help`
2. `cargo e2e paste` nếu đụng tới dán chữ, `cargo e2e hyprland` nếu đụng tới cửa sổ
3. **Trang thật**: `vbctl file mau.m4a <trang>` ít nhất 5 lượt mỗi trang. Bước này không bỏ được.

Sửa `ext/*` thì nên chạy thêm `cargo e2e --exe voice_bridge.py`, vì bản Python dự phòng dùng chung extension.

Bộ thử và server thật dùng cổng khác nhau nên chạy cùng lúc được. Không chạy hai lần `cargo e2e` cùng lúc, vì trùng cổng; riêng `--src` có dải cổng khác.

## 5. Thêm một trang

Điều kiện: trang có nút **đọc chính tả** (chữ vào ô nhập), không phải voice mode (mô hình trả lời).

1. `ext/manifest.json`: thêm tên miền vào `host_permissions` và cả hai `content_scripts.matches`, tăng `version`.
2. `crates/core/src/sources.rs`: thêm vào `Site`. Giao diện: `SITES` trong `src/shared/ipc/sources.ts` và tên trong `src/shared/sites.ts`.
3. Khởi động lại server. Chrome có thể hỏi lại quyền vì có tên miền mới (chưa thử trường hợp này).
4. `open`, rồi `inspect`: `start` phải là đúng nút đọc chính tả.
5. `trace` một đoạn mẫu, rồi `file` 5–10 lượt.
6. Nếu cần: `NEEDS_FRAMES` trong `chat_pages.rs` (cửa sổ phải được vẽ), `trail_ms()` trong `sources.rs` (máy chủ cắt câu cuối).

Phải sửa `page.js` riêng cho một trang là dấu hiệu quy tắc chung còn thiếu. Hãy sửa quy tắc, đừng thêm `if (host === …)`.

## 6. Gỡ cài đặt
`vbctl close`, `Ctrl+C` server, xóa đoạn `voice-bridge` trong `bindings.lua`, gỡ extension, xóa `~/.local/state/voice-bridge` và `~/.config/voice-bridge`.
