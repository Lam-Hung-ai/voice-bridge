# Sprint 9: Ubuntu GNOME từ 22.04

| | |
|---|---|
| Trạng thái | Đạt trên máy sạch trong container; **chưa ai dùng trên máy Ubuntu thật** |
| Phụ thuộc | S2 tới S5 |
| Chạy song song với | S8 |
| Vùng mã | `gnome/`, `crates/engine/src/desktop/gnome/`, `packaging/ubuntu/` |
| Câu hỏi chặn | |

## Mục tiêu
Người dùng Ubuntu (màn hình làm việc GNOME mặc định), từ 22.04 trở lên, cài một gói `.deb` là dùng được: giữ phím, nói, nhả, chữ hiện ở con trỏ (QD-19).

## Cách làm
GNOME không cho ứng dụng thường nghe phím toàn hệ thống, giấu cửa sổ của ứng dụng khác hay dán chữ. Những việc đó nằm trong một **tiện ích GNOME Shell của ta**, ứng dụng gọi qua D-Bus; dịch vụ này chỉ cho `voice-bridge` và `vbctl` gọi.

- GNOME đổi cách nạp mã ở bản 45, nên `gnome/build.sh` ghép một lõi thành hai tiện ích: cho 42–44 và cho 45 trở lên.
- GNOME trước 48 không báo lúc **nhả** phím tắt. Trên đó tiện ích giữ bàn phím trong lúc người dùng giữ phím nói, để thấy được lúc nhả.
- Gói cài hai tiện ích sẵn; ứng dụng tự bật. GNOME chỉ nhận tiện ích mới sau khi đăng nhập lại, nên lần đầu phải đăng xuất rồi đăng nhập một lần.
- GNOME không có lớp nổi: khung báo do tiện ích vẽ thay khung nổi của ứng dụng.

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S9-GNOME-01 | Tiện ích: phím (nhấn, nhả, `Esc`), cửa sổ đang dùng, dán rồi trả clipboard, giấu, hiện, đóng cửa sổ | `gnome/test/probe.py` đạt trên GNOME 42, 46, 50 | ☑ |
| S9-RUST-01 | Lớp `desktop/gnome`, chọn theo `XDG_CURRENT_DESKTOP` | Cả đường ống chạy | ☑ |
| S9-MIC-01 | Thu tiếng khi máy còn PulseAudio (22.04) hay `pw-record` chưa có `--raw` (24.04): dùng `parec` | Đủ chữ | ☑ |
| S9-OPS-01 | Gói `.deb` dựng trên 22.04, cài được trên mọi bản mới hơn | Cài trên máy sạch 22.04, 24.04, 26.04 | ☑ |
| S9-QA-01 | Cả đường ống với gói đã cài, engine trong `vbctl` và trong ứng dụng | Giữ để nói, rảnh tay, `Esc` | ☑ |
| S9-QA-02 | Thử trên máy Ubuntu thật: micro thật, bốn trang chat thật, khung báo, khay | 5/5 lượt mỗi trang | ☐ chờ máy |
| S9-DOC-01 | Hướng dẫn cài ở README và lời công bố bản phát hành | | ☑ |

## Còn chưa làm, chưa biết
- Phiên "Ubuntu on Xorg": tiện ích có thể chạy, chưa thử.
- Chromium bản snap không đọc được `/usr/share`, nên không nạp được tiện ích trình duyệt từ đó. Dùng Google Chrome bản `.deb`.
- Cửa sổ chat đã giấu có thể vẫn hiện biểu tượng ở thanh Dock. Chưa xem bằng mắt.
- Gemini trên GNOME: giấu bằng cách làm trong suốt thay vì thu nhỏ; chưa thử với trang thật.
- Độ trễ mở micro của `parec` với micro thật chưa đo.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 28/12/2026 | Tiện ích đạt 18/18 trên gnome-shell 42.9, 46.0, 50.1, phím bơm qua mutter. Tìm và sửa: trả clipboard làm sập GNOME Shell 46; GNOME 50 bỏ một tham số của khung báo | S9-GNOME-01 |
| 28/12/2026 | Gói `.deb` đạt cả đường ống trên 22.04, 24.04, 26.04 (micro ảo, trang giả): đủ tám từ, chữ tới ô đang gõ sau 1,2 giây. 24.04 lúc đầu không thu được gì vì `pw-record` 1.0 chưa có `--raw` | S9-QA-01, S9-MIC-01 |

## Tổng kết
Chưa đóng: còn S9-QA-02.
