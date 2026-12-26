# webstt: hướng dẫn cho agent

Đọc chính tả toàn hệ thống trên Linux/Hyprland: giữ `F9`, nói, nhả, chữ hiện ở con trỏ. Nguồn nhận dạng là nút đọc chính tả của web chat đã đăng nhập, qua micro ảo PipeWire và một Chrome extension. Trao đổi với người dùng bằng **tiếng Việt**.

## Đọc trước khi sửa
- `docs/01-thiet-ke-tong-the.md`: bức tranh chung. `docs/02-thiet-ke-chi-tiet.md`: mã, giao thức, hằng số.
- `docs/04-kinh-nghiem.md`: lỗi đã gặp và **giả thuyết đã bị bác bỏ**. Đọc trước khi chẩn đoán.
- `docs/08-muc-tieu-ung-dung-desktop.md`: quyết định đã chốt cho ứng dụng desktop. Đọc trước khi viết mã giao diện, phím tắt hay lịch sử.
- `docs/10-ke-hoach-sprint.md`: đang ở sprint nào, tiêu chí kết thúc, vấn đề đã biết. Đọc trước khi bắt đầu việc mới.
- `docs/09-khung-ung-dung-desktop.md`: cấu trúc, ranh giới và kiểm tra của ứng dụng desktop. Cần lý do sâu hơn thì tra đúng mục trong `docs/TAURI2_PRODUCTION_ENGINEERING_GUIDE.md`, đừng đọc cả tệp.

## Bản đồ mã
`webstt.py` máy khách, cửa sổ, chèn chữ · `daemon.py` server: âm thanh, lượt nói, thử lại · `ext/page.js` chạy trong trang · `ext/background.js`, `bridge.js` chuyển tin · `test/run.py` kiểm thử.

Lõi Rust, sẽ thay `daemon.py` và `webstt.py`: `crates/core` logic thuần · `crates/engine` chạy lượt nói, lệnh `vbctl`, phần riêng từng hệ điều hành ở `src/desktop/` và `src/mic/`. Sửa hành vi server thì sửa ở đây; bản Python chỉ sửa lỗi.

Ứng dụng desktop: `src/` giao diện React · `src-tauri/` vỏ Tauri · `tests/contract` mẫu dữ liệu chung · `tests/guardrails` bài thử cho các luật lint và kiến trúc.

## Lệnh
```bash
./start.sh                            # tmux "webstt": tab server + tab test
./webstt.py status | inspect <trang> | trace <audio> <trang> | file <audio> [trang] | stats
test/run.py loi1 loi2 loi3 ket mic khoa kieu_a # ~1 phút, tách riêng khỏi máy thật
test/run.py --exe target/release/vbctl loi1 ... # cùng bộ thử, cho lõi Rust (cargo build --release trước)
pnpm tauri dev                        # ứng dụng desktop
pnpm verify                           # mọi kiểm tra của ứng dụng desktop, giống CI
```

## Quy tắc
1. **Không bao giờ để trang gửi tin nhắn.** Không nới lỏng `danger()`, `stopBtn()`, `find()` khi chưa có bài thử.
2. Sửa `ext/*` phải tăng `version` trong `manifest.json` rồi khởi động lại server; extension tự nạp lại trong Chrome của người dùng.
3. Đạt trên trang mô phỏng là chưa đủ. Kiểm trên trang thật ít nhất 5 lượt mỗi trang trước khi báo xong.
4. Không thêm `if` theo tên miền trong `page.js`; sửa quy tắc chung.
5. Mọi bước chờ trong một lượt dùng `during()`. Mọi lối thoát phải đóng micro và gửi `clean`.
6. Nội dung nói chỉ được ghi vào kho lịch sử của ứng dụng desktop (`docs/08`, mục 6; chưa làm). Không bao giờ ghi vào nhật ký hay số đo. `trace` và `o-nhap-cu.txt` có thể chứa nội dung riêng tư.
7. Người dùng muốn server chạy **trước mắt trong tmux**, không chạy nền. Không khởi động lại server khi họ đang nói thử.
8. Dọn tiến trình thử theo đúng PID hoặc thư mục tạm. Không `pkill -f` mẫu rộng, dễ trúng server thật.
9. Đổi hành vi thì sửa tài liệu trong cùng lần sửa, và ghi vào `docs/07-nhat-ky-cai-tien.md`: trước ra sao, đổi gì, đo được gì.

### Riêng ứng dụng desktop
10. Chỉ dùng **pnpm**, không npm, yarn hay bun. Thêm thư viện phải nêu lý do; chưa dùng thì chưa cài.
11. Giao diện chỉ hiển thị. Gọi Rust qua `src/shared/ipc`; Rust không tin dữ liệu từ giao diện, socket hay tệp.
12. Không làm yếu việc kiểm tra để cho qua: không `any`, không tắt lint, không nới CSP hay `capabilities/`, không sửa kỳ vọng của bài thử cho khớp với lỗi.
13. Báo đúng lệnh đã chạy và kết quả. Chưa chạy thì nói chưa chạy.
