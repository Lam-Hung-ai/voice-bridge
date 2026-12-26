# Vận hành và gỡ lỗi

## 1. Cài trên máy mới

**Cần có:** PipeWire (`pw-cat`, `pw-record`, `pw-link`, `pw-cli`), `pactl`, `ffmpeg`, [`uv`](https://docs.astral.sh/uv/), `setpriv`, `tmux`, `wl-clipboard`, `notify-send`, `gdbus`, Google Chrome, Hyprland bản dùng cấu hình Lua (đã chạy trên 0.57.2, Omarchy; bản khác chưa thử). Chạy kiểm thử cần thêm `chromium`, `Xvfb`, `wireplumber`, `pipewire-pulse`.

1. **Extension**: `chrome://extensions` → bật **Developer mode** và để nguyên → **Load unpacked** → chọn `ext/`. ID phải là `amhcioodpgpempepjkchdoaodfhaedjg`. Chỉ cần nạp ở **một** profile, là profile đã đăng nhập các trang.
2. **Quyền micro**: mở từng trang một lần, bấm nút đọc chính tả, chọn Cho phép.
3. **Phím tắt**: thêm vào `~/.config/hypr/bindings.lua` rồi chạy `hyprctl reload` và `hyprctl configerrors`. Sửa đường dẫn cho đúng:
   ```lua
   local webstt = os.getenv("HOME") .. "/code/voice-bridge/webstt.py"
   o.bind_hold("F9", "Dictate with web chat (hold)", webstt .. " press", "Insert dictated text", webstt .. " release")
   hl.monitor({ output = "WEBSTT", mode = "1280x800@15", position = "-20000x-20000", scale = 1 })
   ```
   `o.bind_hold` là hàm của Omarchy. Hyprland thường thì dùng hai bind riêng cho lúc nhấn và lúc nhả.
   Dòng `hl.monitor` bắt buộc nếu dùng Gemini: thiếu nó, mỗi lần nạp lại cấu hình, màn hình ảo bị kéo về sát màn hình thật.
4. `./start.sh`

## 2. Dùng hằng ngày

`./start.sh` mở tmux `webstt`: tab `server` chạy trước mắt (`Ctrl+C` là tắt hẳn), tab `test` mở bốn trang và để gõ lệnh.

| Ký hiệu trong tab server | Nghĩa |
|---|---|
| `● đang nghe` | Đã nhấn phím |
| `✓ claude.ai 0.95 giây …` | Trang trả chữ, thời gian từ lúc nhả phím |
| `· …` | Thông tin: gửi phím, nạp lại tiện ích, tải lại trang |
| `! …` | Có vấn đề, thường đã tự xử lý bằng cách thử lại |

## 3. Quy trình khi hỏng

```
Không ra chữ
 ├─ tab server có dòng "!" ? ── đọc bảng dưới
 ├─ ./webstt.py status        ── trang có "start" chưa? "mic": "granted"?
 ├─ ./webstt.py inspect <trang> ── có thấy đúng ô nhập và nút không?
 └─ ./webstt.py trace mau.m4a <trang> ── xem diễn biến trong tab server
```

| Thông báo | Nguyên nhân thường gặp | Xử lý |
|---|---|---|
| `tiện ích chưa kết nối` | Chưa nạp, Developer mode bị tắt, Chrome chưa mở | Kiểm tra `chrome://extensions` |
| `chưa mở tab …` | Chưa `open`, hoặc bị chuyển tới trang đăng nhập | `open <trang>`; đăng nhập trong cửa sổ đó (`WEBSTT_VISIBLE=1`) |
| `không chắc nút mic nào. Các nút: …` | Trang đổi giao diện hoặc ngôn ngữ | Xem danh sách nút, thêm từ vào `DICT`/`STOPS`/`DONE`, hoặc `learn <trang>` |
| `đã bấm nhưng trang không mở micro` | Cửa sổ không được vẽ, hộp thoại che, chưa cấp quyền | Xem `khung_hinh_moi_giay` trong `inspect`; cân nhắc thêm trang vào `NEED_FRAMES` |
| `không thấy ô nhập` | Hết đăng nhập, hộp thoại che | Mở cửa sổ ra xem |
| `trang không trả chữ nào` | Nói quá nhỏ, máy chủ trang trả trống | Thường tự chuyển trang |
| `nghi thiếu chữ` | Trang trả cụt, hay gặp ở Gemini | Tự chuyển trang |
| `không có micro nào đang cắm` | Cổng báo chưa cắm | `pactl list sources` |
| `không nối được vào micro ảo` | PipeWire lỗi | `systemctl --user restart pipewire wireplumber` |
| `webstt đang chạy rồi` | Đã có server khác | Dùng cái đang chạy hoặc tắt nó |

Mất câu vừa nói: `./webstt.py retry [trang]`. Bản thu nằm trong RAM của server, tắt server là mất.

### Đọc `trace`
Mỗi dòng là một lần trạng thái đổi: `mic` (micro mở), `nghi` (trang đã nghỉ), `bd` (nút bắt đầu đang thấy), `xin` (trang đã gọi `getUserMedia`), `noi` (hộp thoại, thông báo), `sk` (sự kiện và lệnh gọi, `(giả)` là do mã tạo), `o` (các ô nhập), `nut` (các nút). Ở `o`: `*` ô đang dùng, `^` nằm trên cùng, `(inert)` bị khóa, `(ẩn)` không thấy.

**`trace` và `o-nhap-cu.txt` có thể chứa nội dung bạn nói hoặc bản nháp**, xem trước khi gửi cho người khác.

## 4. Sửa mã

| Sửa gì | Cần làm |
|---|---|
| `ext/*` | **Tăng `version`** trong `manifest.json`, khởi động lại server. Extension và tab tự nạp lại sau khoảng 7 giây |
| `daemon.py` | `Ctrl+C` rồi `./webstt.py serve` |
| `webstt.py` | Có tác dụng ngay |

Trình tự kiểm tra:
1. `test/run.py loi1 loi2 loi3 ket mic khoa kieu_a kieu_b kieu_c`
2. `test/run.py claude grok chatgpt gemini` nếu đụng tới âm thanh hoặc thời gian chờ
3. **Trang thật**: `./webstt.py file mau.m4a <trang>` ít nhất 5 lượt mỗi trang. Bước này không bỏ được.

`test/run.py` và server thật dùng cổng khác nhau nên chạy cùng lúc được. Không chạy hai `run.py` cùng lúc, vì chúng có thể trùng cổng.

## 5. Thêm một trang

Điều kiện: trang có nút **đọc chính tả** (chữ vào ô nhập), không phải voice mode (mô hình trả lời).

1. `ext/manifest.json`: thêm tên miền vào `host_permissions` và cả hai `content_scripts.matches`, tăng `version`.
2. `webstt.py`: thêm vào `URLS`. `daemon.py`: thêm vào `ALIAS` và `PREFER`.
3. Khởi động lại server. Chrome có thể hỏi lại quyền vì có tên miền mới (chưa thử trường hợp này).
4. `open`, rồi `inspect`: `start` phải là đúng nút đọc chính tả.
5. `trace` một đoạn mẫu, rồi `file` 5–10 lượt.
6. Nếu cần: `NEED_FRAMES` (cửa sổ phải được vẽ), `TRAIL` (máy chủ cắt câu cuối).

Phải sửa `page.js` riêng cho một trang là dấu hiệu quy tắc chung còn thiếu. Hãy sửa quy tắc, đừng thêm `if (host === …)`.

## 6. Gỡ cài đặt
`./webstt.py close`, `Ctrl+C` server, xóa đoạn `webstt` trong `bindings.lua`, gỡ extension, xóa `~/.local/state/webstt`.
