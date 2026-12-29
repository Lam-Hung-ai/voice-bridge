# Nhật ký dự án

Dùng chung cho mọi sprint của [kế hoạch](../10-ke-hoach-sprint.md). Mỗi sprint làm trên nhánh riêng; thư mục này là chỗ duy nhất các sprint nói chuyện với nhau.

| Tệp | Ghi gì | Mã |
|---|---|---|
| [loi.md](loi.md) | Lỗi, và báo lỗi cho sprint khác | `L-S3-01` |
| [quyet-dinh.md](quyet-dinh.md) | Quyết định, câu hỏi chờ người dùng | `QD-S3-01`, `Q-S3-01` |
| [rui-ro.md](rui-ro.md) | Rủi ro, nợ kỹ thuật | `RR-S3-01` |
| [thay-doi.md](thay-doi.md) | Đổi phạm vi, thứ tự, hoặc thứ sprint khác đang dựa vào | `TD-S3-01` |

**Khác với các tài liệu có sẵn:** [07](../07-nhat-ky-cai-tien.md) ghi mỗi bản cải thiện gì và đo được gì. [04](../04-kinh-nghiem.md) ghi bài học còn dùng lâu dài. Thư mục này ghi việc **đang diễn ra**. Lỗi mất công tìm thì sửa xong vẫn phải chép bài học vào 04.

## Luật ghi

1. **Ghi khi phát sinh**, không dồn tới cuối sprint.
2. **Mã theo sprint phát hiện:** `L-S3-01`, `L-S3-02`. Hai sprint ghi cùng lúc không trùng mã. Mã không có số sprint (`L-15`, `QD-03`) là của cả dự án hoặc có từ trước khi chia sprint.
3. **Không sửa lịch sử.** Chỉ được đổi cột *Trạng thái*. Ghi sai thì thêm mục mới, ghi "thay cho …".
4. **Liên kết hai chiều:** task ghi mã nhật ký, nhật ký ghi mã task.
5. **Hai nhánh cùng thêm dòng** thì lúc gộp giữ cả hai.
6. **Chỉ người dùng** chuyển một quyết định sang `Chốt`.
7. **Không ghi** nội dung nói, bản nháp trong ô nhập, tên hay email tài khoản. Đoạn trích từ `trace` phải che trước.
8. Mới đọc mã hoặc suy luận thì ghi rõ như vậy, đừng viết như đã thử.

## Mức độ

| Mức | Lỗi |
|---|---|
| **Nghiêm trọng** | Một trong ba việc cấm ở [08](../08-muc-tieu-ung-dung-desktop.md), mục 7: mất câu, micro mở ngầm, dán nhầm cửa sổ. Hoặc trang tự gửi tin nhắn, hoặc nội dung nói lọt ra nhật ký |
| **Cao** | Không ra chữ, người lạ làm giả được một thành phần, hoặc chặn phát hành |
| **Trung bình** | Có cách tránh, hoặc chậm đi thấy rõ |
| **Thấp** | Hiển thị, câu chữ, tài liệu |

## Dòng thời gian

Chỉ ghi mốc của cả dự án: `BẮT ĐẦU`, `KẾT THÚC`, `PHÁT HÀNH`, `ĐỔI KẾ HOẠCH`. Việc trong sprint ghi ở mục "Nhật ký" của tệp sprint đó.

| Ngày | Sprint | Loại | Tóm tắt | Mã |
|---|---|---|---|---|
| 26/12/2026 | S0 | BẮT ĐẦU | Đưa âm thanh thẳng vào trang thay cho micro ảo | |
| 26/12/2026 | S1 | BẮT ĐẦU | Lõi Rust; F9 chuyển sang `vbctl` cùng ngày | |
| 27/12/2026 | — | ĐỔI KẾ HOẠCH | Từ 7 lên 9 sprint, thêm phần còn thiếu để phát hành | TD-01 |
| 27/12/2026 | — | ĐỔI KẾ HOẠCH | Làm cho cả ba hệ điều hành; Windows và macOS chờ có máy mới thử | TD-02, QD-06 |
| 27/12/2026 | — | ĐỔI KẾ HOẠCH | Tách `sprints/` và `nhat-ky/` để các sprint chạy độc lập | TD-03 |
| 27/12/2026 | S3 | BẮT ĐẦU | Phím nói riêng, khung nổi | |
| 27/12/2026 | S2 | BẮT ĐẦU | Ứng dụng tự chạy engine; ghi bù ngày 28/12 | |
| 27/12/2026 | S4 | BẮT ĐẦU | Lịch sử, không mất câu; ghi bù ngày 28/12 | |
| 27/12/2026 | S5 | BẮT ĐẦU | Nguồn và cài đặt; ghi bù ngày 28/12 | |
| 27/12/2026 | S6 | BẮT ĐẦU | Gói cài Arch, phát hành bản Linux; ghi bù ngày 28/12 | |
| 28/12/2026 | S7 | BẮT ĐẦU | Phần làm được khi chưa có máy: bản dựng thử, tờ hướng dẫn, cả đường ống trên CI | |
| 28/12/2026 | S8 | BẮT ĐẦU | Làm trước bộ cài Windows, macOS theo yêu cầu người dùng | QD-18 |
| 28/12/2026 | S9 | BẮT ĐẦU | Ubuntu GNOME từ 22.04 theo yêu cầu người dùng | QD-19 |
| 29/12/2026 | S0 | KẾT THÚC | Bơm thẳng trong trang cho mọi hệ điều hành; người dùng xác nhận giọng thật | S0-QA-04 |
| 29/12/2026 | S6, S8 | PHÁT HÀNH | `v0.1.0`: Omarchy; Ubuntu, Windows, macOS kèm theo (Ubuntu, macOS là bản thử) | QD-20 |
