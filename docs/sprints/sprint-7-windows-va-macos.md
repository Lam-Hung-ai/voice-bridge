# Sprint 7: thử và sửa trên Windows, macOS

| | |
|---|---|
| Trạng thái | Đang làm: Windows 11 đã dùng thật và ổn định (PR #28; người dùng xác nhận 29/12/2026). **macOS còn chờ máy** (Q-03) |
| Phụ thuộc | S2 tới S5; có máy Windows hoặc máy Mac thật. Hai hệ làm riêng được, có máy nào làm trước máy đó |
| Chạy song song với | S6 |
| Vùng mã | Phần Windows, macOS trong `crates/engine/src/desktop/` và `crates/engine/src/mic/` |
| Câu hỏi chặn | Q-03 |

## Mục tiêu
Mã cho hai hệ này viết ở S2 tới S5 khi chưa có máy thật. Sprint này chạy thật, sửa, và cho biết trang nào dùng được. Windows chạy thật từ 28/12/2026; macOS thì **chưa ai chạy**.

## Cách làm khi agent không có máy
- Agent giao bản dựng sẵn từ CI kèm danh sách bước thử. Người có máy chạy, gửi lại kết quả và số đo, không có nội dung nói.
- Lỗi ghi vào [loi.md](../nhat-ky/loi.md) với mã `L-S7-…`, kèm hệ điều hành và phiên bản.
- Chưa có kết quả thì ghi là **chưa thử**, không ghi là đạt.

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S7-QA-01 | Chạy cả đường ống trên máy Windows và macOS của CI: engine, extension, trang giả, cửa sổ ẩn. S5 đã chứng minh máy đó mở được trình duyệt thật | Đủ chữ như trên Linux | ☑ |
| S7-OPS-01 | CI dựng bản thử cho Windows và macOS | Tải về mở được | ☑ |
| S7-DOC-01 | [Danh sách bước thử](../14-thu-tren-windows-macos.md) cho người không biết mã, dưới 30 phút | | ☑ |
| S7-WIN-01 | **Thử trước tiên:** từng trang chat thật có chạy khi cửa sổ bị ẩn không (RR-02). Trang giả thì chạy, đo ở S5; Gemini nhiều khả năng không, vì phải được vẽ | Có câu trả lời cho từng trang | Đang làm: Grok 2/2, ChatGPT 4/4 lượt ra chữ (PR #28). Claude, Gemini chưa ghi kết quả |
| S7-WIN-02 | Đo độ trễ mở micro của `handy-recorder`; trên Linux nó mất khoảng 340 ms | Không mất từ đầu | ☐ Chưa đo |
| S7-WIN-03 | Phím, dán chữ, khung nổi không nhận focus, cửa sổ chạy quyền quản trị | Tiêu chí "micro" và "dán nhầm" | Đang làm: phím, dán chữ, khung nổi dùng thật ổn định. Cửa sổ chạy quyền quản trị chưa ghi kết quả |
| S7-MAC-01 | **Thử trước tiên:** như S7-WIN-01 | Như trên | Chờ máy Mac (Q-03) |
| S7-MAC-02 | Xin quyền Micro và Trợ năng; người dùng từ chối thì hướng dẫn mở lại | Không im lặng khi thiếu quyền | Chờ máy Mac (Q-03) |
| S7-MAC-03 | Như S7-WIN-02 và S7-WIN-03 | Như trên | Chờ máy Mac (Q-03) |

## Xong khi
Trên từng hệ: mỗi trang được hỗ trợ đạt 5/5 lượt; cả ba tiêu chí ở [08](../08-muc-tieu-ung-dung-desktop.md), mục 7 đạt. Trang nào không chạy khi ẩn thì ghi là không hỗ trợ trên hệ đó.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 28/12/2026 | `preview.yml` dựng `.exe` và `.dmg` kèm extension và tờ hướng dẫn. Ngay trên máy CI, bộ cài được cài, mở lên và engine bên trong trả lời. Hộp cảnh báo của hệ khi tải bằng trình duyệt: chưa thử | S7-OPS-01 |
| 28/12/2026 | Tờ [hướng dẫn thử](../14-thu-tren-windows-macos.md). Chưa ai làm theo, nên 30 phút là ước lượng | S7-DOC-01 |
| 28/12/2026 | Cả đường ống đạt trên CI: engine thật, extension thật, trang giả trong cửa sổ ẩn, tệp âm thanh thay micro. Windows 3/3 lượt (3,9 tới 5,2 giây), macOS 3/3 (3,9 tới 7,1 giây), lượt nào máy chủ giả cũng nghe đủ tám từ | S7-QA-01 |
| 28/12/2026 | macOS trên CI, mỗi thứ gặp một lần: trang ẩn trả lời thưa (L-S5-07), và `vbctl inspect` không được trả lời (L-S7-01) | S7-QA-01 |
| 28/12/2026 | PR #28, lần đầu dùng thật trên Windows 11. Sửa: phím nói không chạy khi cửa sổ ứng dụng đang được chọn; hộp thoại xin quyền micro nằm trong cửa sổ ẩn. Tiện ích nay tự cấp quyền, có nút "Cho phép micro" và mã lỗi `PAGE_MICROPHONE_BLOCKED` (extension 0.28.9, giao thức 3). Cửa sổ chính 600x800. Bỏ tên cũ `webstt` | S7-WIN-01, S7-WIN-03, L-S7-03, L-S7-04 |
| 28/12/2026 | Đo trên Windows 11: clippy và bài thử Rust đạt, `pnpm verify:front` 95/95; `pipeline.rs` với Chrome for Testing 4/4 lượt; trang thật Grok 2/2, ChatGPT 4/4 lượt sau khi cho phép lại micro. CI của PR: Linux và Windows đạt, job macOS không được cấp máy | S7-WIN-01 |
| 29/12/2026 | Người dùng xác nhận đã dùng ổn định trên Windows (máy x64), không kèm số lượt từng trang hay số đo | S7-WIN-01, S7-WIN-03 |

## Tổng kết
Chưa đóng. Còn lại:

- **Windows:** đủ 5 lượt trên từng trang (Claude, Gemini chưa có kết quả), đo độ trễ mở micro, cửa sổ chạy quyền quản trị, máy ARM64 thật.
- **macOS:** toàn bộ.
