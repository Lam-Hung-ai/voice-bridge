# Voice bridge: hướng dẫn cho agent

Đọc chính tả toàn hệ thống trên Linux/Hyprland: giữ `F9`, nói, nhả, chữ hiện ở con trỏ; chạm hai lần thì nói rảnh tay. Nguồn nhận dạng là nút đọc chính tả của web chat đã đăng nhập; lõi Rust thu micro rồi đưa âm thanh thẳng vào trang qua một Chrome extension. Trao đổi với người dùng bằng **tiếng Việt**.

## Đọc trước khi sửa
- `docs/01-thiet-ke-tong-the.md`: bức tranh chung. `docs/02-thiet-ke-chi-tiet.md`: mã, giao thức, hằng số.
- `docs/04-kinh-nghiem.md`: lỗi đã gặp và **giả thuyết đã bị bác bỏ**. Đọc trước khi chẩn đoán.
- `docs/11-dut-tu-va-bo-dem-chromium.md`: vì sao đường âm thanh trong `page.js` làm như vậy. Đọc trước khi sửa `play()`, `flush()`, `idle()`, `prime()`.
- `docs/08-muc-tieu-ung-dung-desktop.md`: quyết định đã chốt cho ứng dụng desktop. Đọc trước khi viết mã giao diện, phím tắt hay lịch sử.
- `docs/10-ke-hoach-sprint.md`: đang ở sprint nào, sprint nào giữ vùng mã nào, mức hỗ trợ từng hệ điều hành. Đọc trước khi bắt đầu việc mới, rồi đọc tệp của sprint đó trong `docs/sprints/`.
- `docs/nhat-ky/loi.md`: lỗi đang mở và cách báo lỗi cho sprint khác. Xem lỗi giao cho sprint của mình khi bắt đầu và trước khi mở PR.
- `docs/09-khung-ung-dung-desktop.md`: cấu trúc, ranh giới và kiểm tra của ứng dụng desktop.
- `docs/TAURI2_PRODUCTION_ENGINEERING_GUIDE.md`: **chuẩn bắt buộc cho mã**. Trước mỗi việc đọc mục 14 và mục của phần đang sửa; bảng tra ở `docs/09`, mục 7. Đừng đọc cả tệp.
- Mã nguồn Handy (`~/code/Handy`): dự án cùng loại, đã chạy trên cả ba hệ điều hành. Xem họ giải ra sao trước khi tự nghĩ; phần nào ở đâu và cách mượn: `docs/09`, mục 8.

## Bản đồ mã
**Lõi Rust là bản chính**, F9 và `start.sh` dùng nó: `crates/core` logic thuần · `crates/engine` chạy lượt nói, lệnh `vbctl`, phần riêng từng hệ điều hành ở `src/desktop/` và `src/mic/` · `crates/native` nơi duy nhất được dùng `unsafe`.

Trên GNOME (Ubuntu): `gnome/` là tiện ích GNOME Shell mà `desktop/gnome/` gọi qua D-Bus, vì chỉ chính màn hình làm việc mới nghe được phím, giấu cửa sổ và dán chữ ở đó.

Trong Chrome: `ext/page.js` chạy trong trang · `ext/background.js`, `bridge.js` chuyển tin. Kiểm thử cả đường ống: `crates/e2e`, chạy bằng `cargo e2e`; trang giả ở `test/www`.

**Bản Python là dự phòng, để đối chiếu:** `daemon.py` (server), `voice_bridge.py` (máy khách), `test/run.py` và `test/server.py` (bộ thử). Không thêm tính năng và không sửa hành vi ở đó; muốn biết trước đây làm thế nào thì tra ở đó. Bảng tên tương ứng giữa hai bản: `docs/02`, mục 1. Chưa xóa khi người dùng chưa yêu cầu.

Ứng dụng desktop tự chạy engine bên trong (`crates/engine/src/host.rs`): `src/` giao diện React · `src-tauri/` vỏ Tauri · `tests/contract` mẫu dữ liệu chung · `tests/guardrails` bài thử cho các luật lint và kiến trúc · `tests/extension` bài thử `ext/background.js` với `chrome` giả.

## Lệnh
```bash
./start.sh                            # dựng vbctl, mở tmux "voice-bridge": tab server + tab test
target/release/vbctl status | inspect <trang> | trace <audio> <trang> | file <audio> [trang] | stats | history
cargo e2e [nhóm...]                   # cả đường ống, ~1,5 phút, tự dựng vbctl, tách riêng khỏi máy thật; cargo e2e --help: danh sách nhóm
cargo e2e paste keys opening          # dán chữ, phím, tự mở trang: trong một Hyprland riêng, CI không chạy được
pnpm build && cargo e2e --app [nhóm...]  # cùng bộ thử, với engine chạy trong ứng dụng desktop; `--app keys` thử cả khung nổi
cargo e2e --exe voice_bridge.py [nhóm...]   # cùng bộ thử, cho bản Python dự phòng; chỉ cần khi sửa ext/ hoặc chính nó
pnpm tauri dev                        # ứng dụng desktop
pnpm verify                           # mọi kiểm tra của ứng dụng desktop, giống CI
pnpm build && cargo build -p voice-bridge --features tauri/custom-protocol && pnpm test:native  # ứng dụng đã dựng, cửa sổ thật (Linux)
gnome/test/in-docker.sh 22.04 <deb> <tiện ích đã dựng>  # tiện ích và cả đường ống trên Ubuntu GNOME sạch, cần docker
packaging/ubuntu/build.sh             # gói .deb, chạy trên Ubuntu 22.04
packaging/arch/build.sh               # gói cài cho Arch, từ commit hiện tại; bản phát hành do CI dựng
pnpm rust:chat-windows                # chỉ Windows, macOS: cửa sổ chat và cả đường ống với trình duyệt thật (cần VOICE_BRIDGE_TEST_BROWSER, ffmpeg); CI chạy trên máy của hai hệ đó
```

## Quy tắc
1. **Không bao giờ để trang gửi tin nhắn.** Không nới lỏng `danger()`, `stopBtn()`, `find()` khi chưa có bài thử.
2. Sửa `ext/*` phải tăng `version` trong `manifest.json` rồi khởi động lại server; extension tự nạp lại trong Chrome của người dùng.
3. Đạt trên trang mô phỏng là chưa đủ. Kiểm trên trang thật ít nhất 5 lượt mỗi trang trước khi báo xong.
4. Không thêm `if` theo tên miền trong `page.js`; sửa quy tắc chung.
5. Mọi bước chờ trong một lượt dùng `during()`. Mọi lối thoát phải đóng micro và gửi `clean`.
6. Nội dung nói chỉ được ghi vào kho lịch sử của ứng dụng desktop (`crates/engine/src/history/`), và không ghi gì khi người dùng chọn không lưu. Không bao giờ ghi vào nhật ký hay số đo. `trace` có thể chứa nội dung riêng tư.
7. Người dùng muốn server chạy **trước mắt trong tmux**, không chạy nền. Không khởi động lại server khi họ đang nói thử.
8. Bài thử không được đụng dữ liệu, socket hay trang chat thật: tự đặt `VOICE_BRIDGE_SOCK`, `VOICE_BRIDGE_PORT`, `VOICE_BRIDGE_STATS`, `VOICE_BRIDGE_SITES`, và `VOICE_BRIDGE_TALK_KEY=` để không giành phím của máy. Dọn tiến trình thử theo đúng PID hoặc thư mục tạm. Không `pkill -f` mẫu rộng, dễ trúng server thật.
9. Đổi hành vi thì sửa tài liệu trong cùng lần sửa, và ghi vào `docs/07-nhat-ky-cai-tien.md`: trước ra sao, đổi gì, đo được gì.

### Riêng ứng dụng desktop
10. Chỉ dùng **pnpm**, không npm, yarn hay bun. Thêm thư viện phải nêu lý do; chưa dùng thì chưa cài.
11. Giao diện chỉ hiển thị. Gọi Rust qua `src/shared/ipc`; Rust không tin dữ liệu từ giao diện, socket hay tệp.
12. Không làm yếu việc kiểm tra để cho qua: không `any`, không tắt lint, không nới CSP hay `capabilities/`, không sửa kỳ vọng của bài thử cho khớp với lỗi.
13. Báo đúng lệnh đã chạy và kết quả. Chưa chạy thì nói chưa chạy.
14. Viết cho cả Linux, Windows và macOS ngay từ đầu; phần riêng từng hệ chỉ nằm ở `src/desktop/`, `src/mic/`, `config.rs`, `crates/native`, và phần cửa sổ của `src-tauri/src/overlay.rs`. Windows, macOS mới biên dịch được thì ghi là chưa thử.
15. **Từ sprint 2, mọi tên trong mã là tiếng Anh chuẩn:** biến, hàm, kiểu, tệp, thư mục, kịch bản, khóa JSON, cột dữ liệu, mã lỗi, tên bài thử và nhóm thử. Không viết tiếng Việt không dấu (`dang_thu`, `dong-goi.sh`). Tài liệu và ghi chú trong mã viết tiếng Việt, giữ nguyên thuật ngữ chuyên ngành tiếng Anh (event, socket, worktree, thread…), đừng dịch gượng; câu hiện cho người dùng có cả Việt và Anh. Gặp tên cũ trong đoạn đang sửa thì đổi luôn.
16. Chỉ sửa trong vùng mã của sprint mình. Lỗi ở vùng khác thì ghi vào `docs/nhat-ky/loi.md`, không tự sửa.
