# Sprint 3: phím và khung nổi

| | |
|---|---|
| Trạng thái | Chưa bắt đầu |
| Phụ thuộc | S2-DOC-01, S2-RUST-07 |
| Chạy song song với | S4, S5 |
| Vùng mã | Máy trạng thái phím trong `crates/core` (mới), phần bàn phím và clipboard của `crates/engine/src/desktop/`, `src/features/overlay/` (mới), cửa sổ khung nổi trong `src-tauri/` |
| Câu hỏi chặn | Không |

## Mục tiêu
Giữ để nói, chạm hai lần để rảnh tay, `Esc` để hủy, khung sóng âm. Quyết định chi tiết: [08](../08-muc-tieu-ung-dung-desktop.md), mục 5.

## Không làm
Màn hình đổi phím (S5); sprint này chỉ đọc phím từ cài đặt. Trạng thái "Đang mở Claude…" có sẵn trên khung nổi, nhưng tự mở trang là việc của S5.

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S3-RUST-01 | **Thử trước tiên** (L-15): ứng dụng tự gán phím trên Hyprland lúc chạy bằng `hyprctl eval`, gán lại mỗi khi cấu hình nạp lại, biết khi phím đã có người dùng. Không ổn thì giữ cách gọi `vbctl` | Ghi kết quả vào [04](../04-kinh-nghiem.md), đóng RR-03 | ☐ |
| S3-RUST-02 | Máy trạng thái phím trong `crates/core`: giữ, chạm hai lần, chạm nhầm, hủy, hoàn tác, chống rung 30 ms, đợi 50 ms sau khi nhả | Bài thử thuần, chạy trên cả ba hệ, không cần bàn phím thật | ☐ |
| S3-RUST-03 | Nguồn phím cho từng hệ điều hành. Nhấn và nhả vào một hàng đợi, kèm thời điểm phím thật sự đổi | Chạm cực nhanh, nhả trước nhấn: micro đóng | ☐ |
| S3-RUST-04 | Mất nguồn phím khi đang thu thì dừng thu, và vẫn nhận dạng câu đó | Có bài thử | ☐ |
| S3-RUST-05 | Khóa màn hình hoặc máy sắp ngủ: dừng thu, nhận dạng, để chữ ở clipboard, không dán (L-21) | Máy thức dậy thì lượt nói đầu tiên chạy được | ☐ |
| S3-RUST-06 | Dán chữ: biết chắc ứng dụng đích đã đọc clipboard rồi mới trả lại nội dung cũ, giữ đủ định dạng (L-03, L-S1-02). Windows, macOS theo `paste_tx` của Handy; Linux họ chưa có, phải tự làm ([09](../09-khung-ung-dung-desktop.md), mục 8) | `cargo e2e paste` có ca ứng dụng đọc chậm | ☐ |
| S3-APP-01 | Cửa sổ khung nổi: không nhận bàn phím, không chiếm focus; sửa lỗi bóng mờ (L-09) | Hiện và ẩn 50 lần, cửa sổ đang dùng không đổi | ☐ |
| S3-UI-01 | Sáu trạng thái của khung nổi, sóng âm theo giọng thật, nút Thử lại và Hoàn tác | Sóng chỉ nhảy khi micro thật sự có tiếng | ☐ |

## Ba hệ điều hành

| Phần | Linux (Omarchy) | Windows | macOS |
|---|---|---|---|
| Phím | Cổng `GlobalShortcuts` (`ashpd`) | `handy-keys` | `handy-keys`; người dùng phải cấp quyền Trợ năng. Khi một ứng dụng đang mở ô mật khẩu, macOS chặn phím: phải có đường dự phòng |
| Dán chữ | `wl-clipboard` và phím dán của Omarchy | `Ctrl+V`; báo rõ khi cửa sổ đích chạy quyền quản trị, vì Windows chặn dán vào đó | `Cmd+V`, cũng cần quyền Trợ năng |
| Khung nổi | `gtk-layer-shell` | Cửa sổ luôn trên cùng, không nhận focus | Bảng nổi không kích hoạt ứng dụng |
| Biết máy khóa, ngủ | `logind` | Thông báo phiên của Windows | Thông báo của `NSWorkspace` |

Cột Windows và macOS là cách dự kiến, chưa thử.

## Xong khi
- Qua tiêu chí "micro" và "dán nhầm" ở [08](../08-muc-tieu-ung-dung-desktop.md), mục 7, trên Linux.
- L-01, L-03, L-09, L-15, L-21 có bài thử.
- Người dùng dùng thay F9 cũ một ngày.
- Windows, macOS: đã viết đủ bảng trên, CI đạt.

## Giao cho sprint khác
- **S4:** nút Thử lại và Hoàn tác gọi vào đâu.
- **S5:** cách kiểm một phím có dùng được không, để làm màn hình đổi phím; khung nổi hiện được "Đang mở…".

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|

## Tổng kết
Chưa đóng.
