# Sprint 0: chốt cách đưa âm thanh

| | |
|---|---|
| Trạng thái | Đã đóng 29/12/2026 |
| Phụ thuộc | Không |
| Vùng mã | `ext/page.js` (phần âm thanh) |
| Câu hỏi chặn | Q-01 |

## Mục tiêu
Một cách đưa âm thanh vào trang cho mọi hệ điều hành: bơm thẳng trong trang.

## Task

| Mã | Việc | Trạng thái |
|---|---|---|
| S0-EXT-01 | Trang mở kèm micro thật trong lúc nói để Chrome không khóa âm thanh, rồi bỏ hết tiếng đó | ☑ |
| S0-QA-01 | Nhóm thử `khoa`: không cờ autoplay, không ai bấm vào trang | ☑ |
| S0-QA-02 | Trang thật: nhả phím đúng lúc dứt lời | ☑ |
| S0-QA-03 | Trang thật: câu dài | ☑ |
| S0-QA-04 | **Giọng thật của người dùng**, ít nhất 5 câu, bằng F9 ở chế độ mới | ☑ Người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026) |

## Xong khi
Các mục trên đạt. Không đạt thì Linux quay lại micro ảo, phần còn lại của kế hoạch không đổi.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 27/12/2026 | Tệp số đo có 17 lượt trên Claude từ sau 19:45 ngày 26/12, có tiếng ồn nền nên nhiều khả năng là giọng thật. Chưa biết chữ có đúng không | S0-QA-04 |
| 29/12/2026 | Người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026). Trả lời Q-01 | S0-QA-04 |

## Tổng kết
Đóng ngày 29/12/2026. Bơm thẳng trong trang là cách đưa âm thanh cho mọi hệ điều hành, không phải quay lại micro ảo. Đạt bài thử âm thanh bị khóa, câu dài và nhả phím đúng lúc dứt lời trên trang thật, và giọng thật của người dùng. Chưa thử: macOS với trang thật.
