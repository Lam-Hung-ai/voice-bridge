# Sprint 4: không mất câu

| | |
|---|---|
| Trạng thái | Chưa bắt đầu |
| Phụ thuộc | S2-DOC-01, S2-RUST-08 |
| Chạy song song với | S3, S5 |
| Vùng mã | Kho lịch sử trong `crates/engine/` (mới), phần thu và giữ bản thu, `src/features/history/` (mới) |
| Câu hỏi chặn | Không |

## Mục tiêu
Nói xong là không bao giờ mất câu, kể cả khi trang lỗi hoặc ứng dụng bị giết. Quyết định chi tiết: [08](../08-muc-tieu-ung-dung-desktop.md), mục 6.

## Không làm
Gắn sao, xuất tệp, nghe lại, tìm kiếm nâng cao.

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S4-RUST-01 | Ghi âm thanh ra đĩa trong lúc nói (L-02) | Giết ứng dụng giữa lượt, mở lại vẫn còn phần đã nói | ☐ |
| S4-RUST-02 | Kho lịch sử SQLite (`rusqlite`): chữ 14 ngày, âm thanh 1 ngày. Bản nháp sao lưu từ ô nhập cũng theo hạn này (L-10) | Quá hạn thì mất cả trong kho lẫn trên đĩa | ☐ |
| S4-RUST-03 | Cấu trúc dữ liệu có số phiên bản, sao lưu trước khi nâng cấp | Nâng cấp hỏng giữa chừng: dữ liệu cũ còn nguyên | ☐ |
| S4-RUST-04 | Đĩa đầy, không ghi được, tệp hỏng: vẫn nói và ra chữ, chỉ báo câu này không được lưu | Có bài thử cho từng ca | ☐ |
| S4-RUST-05 | Lựa chọn "Không lưu": không ghi gì ra đĩa, kể cả tạm | Bài thử tìm trong thư mục dữ liệu: không có gì | ☐ |
| S4-UI-01 | Màn hình lịch sử: sao chép, thử lại. Câu lỗi vẫn có mặt | | ☐ |
| S4-UI-02 | Mở lại sau khi tắt đột ngột thì hỏi "Khôi phục câu đang nói dở?" | | ☐ |

## Ba hệ điều hành
Mã dùng chung hoàn toàn; `rusqlite` đóng kèm SQLite. Phần khác nhau chỉ là **quyền tệp**: Linux và macOS đặt `0600`; Windows dựa vào thư mục riêng của tài khoản. Bài thử đơn vị phải chạy trên cả ba hệ trong CI.

## Xong khi
- Qua tiêu chí "mất câu" ở [08](../08-muc-tieu-ung-dung-desktop.md), mục 7: trang lỗi, mất mạng, tắt Chrome, giết ứng dụng giữa lượt, đĩa đầy.
- Nội dung nói chỉ nằm trong kho lịch sử, không ở nhật ký hay số đo.
- `PRIVACY.md` đã ghi việc lưu chữ và âm thanh trên máy. Hiện tệp này nói là không ghi ra đĩa.

## Giao cho sprint khác
- **S3:** lệnh thử lại một câu theo mã.
- **S5:** các giá trị của cài đặt "Giữ lịch sử".
- **S6:** đường dẫn dữ liệu, để gỡ cài đặt và để nút "Báo lỗi" không lấy nhầm.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|

## Tổng kết
Chưa đóng.
