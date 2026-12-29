# Sprint 4: không mất câu

| | |
|---|---|
| Trạng thái | Đã gộp vào `main` (PR #13); người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026). Chưa đóng: còn rà tiêu chí "mất câu", và CI macOS trên `main` chưa chạy được |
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
| S4-RUST-01 | Ghi âm thanh ra đĩa trong lúc nói (L-02) | Giết ứng dụng giữa lượt, mở lại vẫn còn phần đã nói | ☑ |
| S4-RUST-02 | Kho lịch sử SQLite (`rusqlite`): chữ 14 ngày, âm thanh 1 ngày. Bản nháp sao lưu từ ô nhập cũng theo hạn này (L-10) | Quá hạn thì mất cả trong kho lẫn trên đĩa | ☑ |
| S4-RUST-03 | Cấu trúc dữ liệu có số phiên bản, sao lưu trước khi nâng cấp | Nâng cấp hỏng giữa chừng: dữ liệu cũ còn nguyên | ☑ |
| S4-RUST-04 | Đĩa đầy, không ghi được, tệp hỏng: vẫn nói và ra chữ, chỉ báo câu này không được lưu | Có bài thử cho từng ca | ☑ |
| S4-RUST-05 | Lựa chọn "Không lưu": không ghi gì ra đĩa, kể cả tạm | Bài thử tìm trong thư mục dữ liệu: không có gì | ☑ |
| S4-UI-01 | Màn hình lịch sử: sao chép, thử lại. Câu lỗi vẫn có mặt | | ☑ |
| S4-UI-02 | Mở lại sau khi tắt đột ngột thì hỏi "Khôi phục câu đang nói dở?" | | ☑ |
| S4-RUST-06 | Chữ sai mà không báo khi trang bị đứng (L-S2-05) | `cargo e2e first_turn`; thử lại được từ lịch sử; số lần hụt có trong số đo | ☑ phần câu đầu sau khi mở trang; trang đứng quá 240 ms thì giao S5 |

## Ba hệ điều hành
Mã dùng chung hoàn toàn; `rusqlite` đóng kèm SQLite. Phần khác nhau chỉ là **quyền tệp**: Linux và macOS đặt `0600`; Windows dựa vào thư mục riêng của tài khoản. Bài thử đơn vị phải chạy trên cả ba hệ trong CI.

## Xong khi
- Qua tiêu chí "mất câu" ở [08](../08-muc-tieu-ung-dung-desktop.md), mục 7: trang lỗi, mất mạng, tắt Chrome, giết ứng dụng giữa lượt, đĩa đầy.
- Nội dung nói chỉ nằm trong kho lịch sử, không ở nhật ký hay số đo.
- `PRIVACY.md` đã ghi việc lưu chữ và âm thanh trên máy. Hiện tệp này nói là không ghi ra đĩa.

## Giao cho sprint khác
- **S5:**
  - Cài đặt `keepHistory` trong `settings.rs`: `nothing`, `oneDay`, `fourteenDays` (mặc định), `forever`. Nay chỉ đọc lúc engine khởi động; đổi xong phải dựng lại engine. Chọn `nothing` là **xóa ngay mọi thứ đã lưu**, nên giao diện phải hỏi lại trước.
  - Câu "Câu bạn nói được lưu trên máy này 14 ngày để tìm lại." đã có trên màn hình lịch sử, còn thiếu nút [Đổi].
  - L-S2-05, phần trong `ext/page.js` (trang đứng quá 240 ms): khi trang hụt tiếng, `play()` nạp thêm 140–240 ms im lặng vào giữa từ. Tiếng đã dồn sẵn phía sau cũng là đệm, nên có thể nạp ít hơn hẳn. Phải thử trên bốn trang thật.
- **S6:** nội dung nói chỉ nằm trong thư mục `history` cạnh `turns.jsonl` ([02](../02-thiet-ke-chi-tiet.md), mục 9). Nút "Báo lỗi" không được lấy gì trong đó; gỡ cài đặt thì hỏi có xóa không.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 27/12/2026 | Mọi việc chạm đĩa dồn vào một thread riêng, nhận việc theo thứ tự: đĩa chậm hay đầy cũng không làm trễ lượt nói | S4-RUST-01, S4-RUST-04 |
| 27/12/2026 | Khôi phục thì để chữ ở clipboard thay vì dán: mở lại ứng dụng xong, người dùng có thể đang ở cửa sổ khác hẳn | S4-UI-02, QD-S4-01 |
| 27/12/2026 | Thử bằng cách giết engine thật khi đang nói: còn 1,7 trong 1,9 giây, thiếu là do micro chưa giao kịp, không phải do ghi đĩa | S4-RUST-01 |
| 27/12/2026 | Cố tình phá ba chỗ (không ghi tiếng, tắt `secure_delete`, hoàn tác mà không ghi lại): bài thử bắt được cả ba | |
| 27/12/2026 | Bản nháp dài hơn 1 MB vượt giới hạn dòng trả lời, cả danh sách không đọc được. Lặp lại bằng bài thử rồi nâng giới hạn theo cỡ tin lớn nhất của WebSocket | S4-RUST-02 |
| 27/12/2026 | CI đỏ ba lần vì cùng một kiểu: câu đầu sau khi mở trang bị đứt một từ. Đo trên 24 máy CI rồi giữ đệm dày cho đúng câu đó | S4-RUST-06, L-S2-05 |
| 27/12/2026 | CI hỏng thêm một câu đầu dù đã đệm 240 ms: trang đứng lâu hơn thế. Không đệm dày hơn được, nên phát lại câu đó một lần từ bản thu | S4-RUST-06, L-S2-05 |
| 27/12/2026 | Nhóm `history` trên CI hỏng 10/32 lần ở đúng một từ. Cho bài thử nghe thẳng bản thu trên đĩa thì thấy lỗ đã có sẵn: PipeWire khựng khi Chrome đang giữ micro mà bị giết. Engine lưu đúng; sửa phép so của bài thử | S4-RUST-01 |
| 29/12/2026 | Người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026) | |

## Tổng kết
Chưa đóng.
