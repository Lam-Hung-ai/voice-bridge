# Sprint 1: lõi Rust

| | |
|---|---|
| Trạng thái | Đang làm: phần lõi và dùng thử đã xong, còn Chrome Web Store (Q-02) |
| Phụ thuộc | S0 |
| Chạy song song với | S2. Phần còn lại của S1 chỉ đụng `ext/`, CI và hằng số trong `config.rs` |
| Vùng mã | `ext/manifest.json`, `.github/workflows/`, `crates/e2e/` |
| Câu hỏi chặn | Q-02 (chỉ chặn phần nộp Store) |

## Mục tiêu
Chuyển `daemon.py` và `voice_bridge.py` sang Rust. Extension vẫn là JavaScript vì Chrome bắt buộc, giao diện vẫn là React. Bộ thử `test/run.py` ban đầu giữ bằng Python để có cái mà so; lõi đã khớp rồi mới chuyển sang Rust (`crates/e2e`).

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S1-RUST-01 | `crates/core`: logic thuần, không mạng, không hệ điều hành | | ☑ |
| S1-RUST-02 | `crates/engine` và lệnh `vbctl`, giữ nguyên giao thức socket | | ☑ |
| S1-APP-01 | Ứng dụng Tauri hỏi engine qua cùng một thư viện | | ☑ |
| S1-RUST-03 | L-01, L-04, L-05, L-06, L-14 | | ☑ |
| S1-QA-01 | `test/run.py --exe target/release/vbctl` đạt mọi nhóm; ba trang thật 5/5; độ trễ trong mức cho phép | | ☑ |
| S1-QA-02 | Chuyển bộ thử sang Rust, đủ mọi phép kiểm của `test/run.py` | | ☑ |
| S1-QA-03 | Thử phần dán chữ của `vbctl` | | ☑ |
| S1-OPS-01 | Kiểm tra kiểu và lint lõi cho Windows, macOS (`rust:portable`) | | ☑ |
| S1-QA-04 | Người dùng dùng F9 với engine Rust một ngày, kể cả giọng thật | Không phải quay về bản Python | ☑ Người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026) |
| S1-OPS-02 | Chạy `cargo e2e` trong CI (L-13) | Cố ý làm hỏng một bước thì CI đỏ | ☑ |
| S1-OPS-03 | CI biên dịch, lint và chạy bài thử đơn vị trên máy Windows, macOS của GitHub, gồm cả vỏ Tauri (L-27) | Cả ba hệ xanh, và nằm trong `quality-gate` | ☑ |
| S1-EXT-01 | Báo cả khi extension mới hơn ứng dụng (L-17). Phải xong trước khi nộp Store, vì từ đó extension tự cập nhật | Bài thử cho cả hai chiều lệch | ☑ |
| S1-EXT-02 | Tên và mô tả theo **Voice bridge** thay cho `voice-bridge`, biểu tượng, lý do xin từng quyền | Gói nộp không còn chữ `voice-bridge` ở chỗ người dùng thấy | ☑ |
| S1-DOC-01 | Trang chính sách riêng tư, Việt và Anh ([Store bắt buộc](https://developer.chrome.com/docs/webstore/program-policies/privacy)) | Có địa chỉ công khai để điền vào Store | ☑ [PRIVACY.md](../../PRIVACY.md); hồ sơ nộp: [12](../12-cua-hang-chrome.md) |
| S1-EXT-05 | Trang giới thiệu trong extension: nói rõ dữ liệu nào đi đâu, và phải bấm đồng ý mới dùng được (L-S1-01) | Chưa đồng ý thì không có âm thanh nào vào trang, và người dùng biết phải bấm ở đâu | ☑ |
| S1-EXT-03 | Đưa bản nháp lên Store, chép khóa công khai về `manifest.json`, đổi `EXTENSION_ID` theo (L-16) | ID nạp tay trùng ID trên Store; F9 chạy lại sau khi người dùng nạp lại extension | ☐ chờ Q-02 |
| S1-EXT-04 | Nộp extension, chế độ không niêm yết | Store nhận hồ sơ | ☐ chờ Q-02 |
| S1-RUST-04 | Bỏ `daemon.py`, `voice_bridge.py` và phần micro ảo | | Hoãn: người dùng muốn giữ để đối chiếu; chỉ xóa khi họ yêu cầu |

## Xong khi
Các task trên xong, trừ S1-RUST-04. Độ trễ cho phép: Claude và ChatGPT không chậm hơn bản Python dùng micro ảo quá 50 ms. Store duyệt xong chưa thì không chặn việc đóng sprint, chỉ chặn S6.

## Giao cho sprint khác
- **Tất cả:** CI trên ba hệ điều hành.
- **S5, S6:** ID cố định của extension, và quy tắc báo lệch phiên bản.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 26/12/2026 | Chi tiết các bản đã làm: [07](../07-nhat-ky-cai-tien.md) | |
| 27/12/2026 | Extension 0.25.0: tên, biểu tượng, hai ngôn ngữ, báo lệch phiên bản hai chiều. `cargo e2e` đạt với cả lõi Rust và bản Python | S1-EXT-01, S1-EXT-02 |
| 27/12/2026 | Phát hiện Store đòi xin đồng ý ngay trong extension | L-S1-01 |
| 27/12/2026 | CI lần đầu chạy trên Windows, macOS: lõi, engine và vỏ Tauri đều qua | S1-OPS-03, L-27 |
| 27/12/2026 | `cargo e2e` lần đầu chạy trong CI: đủ chữ mọi lượt. Hỏng một phép vì máy CI thiếu `uv` cho bản Python; đã ghim `uv` ở `mise.toml` | S1-OPS-02 |
| 27/12/2026 | SonarCloud báo 8 chỗ ở phần xin đồng ý, đã sửa hết, không tắt cảnh báo nào | S1-EXT-05 |
| 29/12/2026 | Người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026) | S1-QA-04 |

## Tổng kết
Chưa đóng.
