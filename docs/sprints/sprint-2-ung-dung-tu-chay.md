# Sprint 2: ứng dụng tự chạy

| | |
|---|---|
| Trạng thái | Đã vào `main`; người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026). Chưa đóng: còn thử lại L-S2-01 tới L-S2-05, và CI macOS trên `main` chưa chạy được |
| Phụ thuộc | Lõi Rust của S1 (đã xong) |
| Chạy song song với | Phần còn lại của S1 |
| Vùng mã | `src-tauri/`, `src/app/`, `src/shared/`, `crates/engine/src/main.rs`, `server.rs`, `config.rs` |
| Câu hỏi chặn | Không |

## Mục tiêu
Mở ứng dụng là nói được, không cần tmux. F9 vẫn đi qua `vbctl press` và `release`, chỉ đổi chỗ chạy engine.

Đây là **nền cho S3, S4, S5**. Ba sprint đó bắt đầu được ngay khi S2-DOC-01 vào `main`, không phải đợi cả S2 xong.

## Không làm
Phím mới, khung nổi (S3). Lịch sử (S4). Chọn nguồn, màn hình cài đặt (S5).

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S2-DOC-01 | **Chốt hợp đồng chung, làm trước tiên:** danh sách sự kiện, mã lỗi, các khóa cài đặt, tất cả bằng tên tiếng Anh. Mẫu dữ liệu đặt ở `tests/contract` | Bài thử Rust và bài thử giao diện cùng đọc mẫu đó | ☑ |
| S2-RUST-01 | Chuyển nhấn, nhả, dán chữ, mở và đóng trang từ `main.rs` vào thư viện; `vbctl` chỉ gọi lại (L-18) | `cargo e2e` đạt, `vbctl` không đổi cách dùng | ☑ |
| S2-RUST-02 | Kết nối giữ mở để nhận sự kiện: trạng thái, thời gian, độ to giọng, kết quả, lỗi | Bên nhận chậm hoặc biến mất không làm chậm lượt nói | ☑ |
| S2-RUST-03 | Lõi và extension trả **mã lỗi**, bỏ ba chỗ so chuỗi (L-20) | Không còn `contains("…")` với câu tiếng Việt | ☑ |
| S2-RUST-04 | Nơi lưu cài đặt: một tệp, có số phiên bản | Tệp hỏng thì dùng mặc định và giữ lại bản hỏng | ☑ |
| S2-RUST-05 | Nhật ký ra tệp, giới hạn dung lượng, không có nội dung nói (L-19) | Bài thử nói một câu rồi tìm câu đó trong nhật ký: không thấy | ☑ |
| S2-RUST-06 | Dữ liệu chuyển từ thư mục `voice-bridge` sang thư mục riêng của ứng dụng theo từng hệ điều hành | `vbctl stats` vẫn thấy số đo cũ | ☑ |
| S2-RUST-07 | Tách `desktop/hyprland.rs`: cửa sổ chat (S5 dùng) và bàn phím, clipboard, thông báo (S3 dùng) | S3 và S5 không phải sửa cùng tệp | ☑ |
| S2-RUST-08 | Tách `engine.rs`: phần nhớ trang và nguồn (S5), phần thu và giữ bản thu (S4), phần điều khiển lượt nói | Không đổi hành vi, `cargo e2e` đạt | ☑ |
| S2-RUST-09 | Đổi các tên tiếng Việt còn lại sang tiếng Anh (QD-13, QD-14): khóa JSON, tên nhóm thử, kịch bản, thư mục. Tham số của trang giả `test/www` giữ nguyên vì `test/run.py` dùng chung | `vbctl stats` vẫn đọc được số đo cũ | ☑ |
| S2-APP-01 | Engine chạy trong ứng dụng, trên một luồng riêng. Đang có `vbctl serve` thì dùng cái đó, không mở cái thứ hai | Giết ứng dụng giữa lượt thì micro đóng | ☑ |
| S2-APP-02 | Khay hệ thống, chạy cùng máy, chỉ một bản chạy. Đóng cửa sổ vẫn nghe phím; thoát ở khay thì đóng micro và các cửa sổ chat | Mở lần hai thì hiện cửa sổ đang có | ☑ |
| S2-UI-01 | Bảng chữ Việt và Anh, mặc định theo ngôn ngữ hệ thống; màn hình trạng thái dùng sự kiện, thôi hỏi từng lần | Thiếu một câu ở một ngôn ngữ thì bài thử hỏng | ☑ |
| S2-DOC-02 | Sửa ghi chú cũ trong `src-tauri/src/lib.rs` (L-28), cập nhật [02](../02-thiet-ke-chi-tiet.md), [03](../03-van-hanh-go-loi.md), [09](../09-khung-ung-dung-desktop.md) | | ☑ |

`start.sh` vẫn còn để phát triển.

## Ba hệ điều hành

| Phần | Linux | Windows | macOS |
|---|---|---|---|
| Khay, chạy cùng máy, một bản chạy | Plugin của Tauri | Như bên | Như bên |
| Micro | `pw-record`, đã chạy | `handy-recorder`, đã viết | `handy-recorder`, đã viết; phải khai lý do xin micro, nếu không hệ thống chặn |
| Thư mục dữ liệu, cài đặt, nhật ký | Theo XDG | `AppData` | `Application Support` |

## Xong khi
- Người dùng dùng F9 một ngày chỉ với ứng dụng, không mở tmux.
- `cargo e2e` đạt với engine chạy trong ứng dụng; độ trễ không tăng quá 50 ms.
- Windows, macOS: CI biên dịch và chạy bài thử đơn vị đạt.

## Giao cho sprint khác
- **S3:** event `engine-view` (trạng thái, thời gian, độ to giọng mỗi 50 ms) gửi tới mọi cửa sổ, nên khung nổi chỉ việc nghe; câu cho mọi mã lỗi ở `src/shared/i18n/messages.ts`; `press()`, `release()` trong `dictation.rs`. Khóa cài đặt cho phím thì S3 tự thêm vào `Settings`.
- **S4:** phần thu đã tách (`engine/capture.rs`), thư mục dữ liệu ở `config.rs`. Khóa cài đặt cho thời gian giữ thì S4 tự thêm vào `Settings`.
- **S5:** phần nguồn đã tách (`engine/pages.rs`, `chat_pages.rs`), `settings.rs`, bảng chữ hai ngôn ngữ. `sites_to_open()` trong `config.rs` đang cố định Claude và Grok, thay bằng danh sách nguồn người dùng chọn. Màn hình cài đặt cần có nút thoát và khởi động cùng máy (L-S2-03).

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 27/12/2026 | Tách `engine.rs` và lớp `Desktop` trước khi thêm gì mới; đối chiếu từng dòng, không mất mã nào | S2-RUST-07, S2-RUST-08 |
| 27/12/2026 | Bài thử với extension giả bắt được `Recording::default()` có ngưỡng nghe bằng 0: nửa giây đầu tiếng ồn nào cũng thành giọng nói. Đã làm cho giống `new()` | S2-RUST-02 |
| 27/12/2026 | Nhóm `paste` bắt được: bản Python không gửi mã lỗi nên im lặng cũng hiện thông báo. Đã giữ lại cách nhận theo câu, chỉ cho bản đó | S2-RUST-01 |
| 27/12/2026 | Nhóm `hyprland` chỉ đáng tin khi không ai đụng máy: người dùng chuyển cửa sổ là nó báo hỏng | |
| 27/12/2026 | Bài thử engine thật trên máy macOS của GitHub hỏng 4/4: engine không bật được trên macOS (L-S2-02). Đã sửa | S2-RUST-02 |
| 27/12/2026 | Khởi động cùng máy không đưa vào tệp cài đặt: hệ điều hành giữ câu trả lời, người dùng tắt được nó ở ngoài ứng dụng | S2-APP-02 |
| 27/12/2026 | Bài thử lỡ chuyển dữ liệu thật trên máy sang thư mục mới; đã trả lại đủ và chặn từ trong mã | S2-RUST-06 |
| 27/12/2026 | Đổi khóa JSON theo Q-06. Bảng số đo cũ (478 lượt thật) in ra giống hệt bản `vbctl` trước khi đổi | S2-RUST-09 |
| 29/12/2026 | Người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026) | |

## Tổng kết
Chưa đóng.
