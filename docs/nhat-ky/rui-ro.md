# Rủi ro và nợ kỹ thuật

Rà lại lúc bắt đầu và kết thúc mỗi sprint, cập nhật hai cột cuối. Luật chung: [README](README.md).

| Mã | Rủi ro | Khả năng | Ảnh hưởng | Giảm thiểu | Sprint | Trạng thái | Rà gần nhất |
|---|---|---|---|---|---|---|---|
| RR-01 | Chrome Web Store không duyệt extension; người dùng phải nạp bằng tay | Trung bình | Cao | Nộp bản không niêm yết thật sớm. Chờ duyệt không chặn S2 tới S5, chỉ chặn S6 | S1 | Mở | 27/12/2026 |
| RR-02 | Trang chat **không chạy khi cửa sổ bị ẩn** trên Windows, macOS. Chrome trên Windows coi cửa sổ bị che như tab nền: [ngừng vẽ và làm chậm mã](https://chromium.googlesource.com/chromium/src/+/master/docs/windows_native_window_occlusion_tracking.md). Đã đo trên máy của CI: trang ẩn ngừng vẽ nhưng vẫn trả lời tin từ server, giống lúc ẩn trên Hyprland ([04](../04-kinh-nghiem.md)). Gemini trên Windows nay có cách ẩn mà vẫn được vẽ, mới thử với trang giả (L-S5-06) | Trung bình | Cao | Thử bốn trang thật là phép thử đầu tiên của S7. Trang nào không chạy thì ghi là không hỗ trợ trên hệ đó | S7 | Theo dõi | 27/12/2026 |
| RR-03 | Ứng dụng không tự gán được phím trên Hyprland (L-15); người dùng phải sửa tệp cấu hình | Trung bình | Cao | Đã thử ở S3: tự gán được, không sửa tệp cấu hình. Phím đã có chủ thì vẫn gọi được qua `vbctl` | S3 | Đóng | 27/12/2026 |
| RR-04 | Mã Windows, macOS viết mà không chạy thử, lỗi dồn lại tới S7 | Chắc chắn | Trung bình | Phần riêng từng hệ thật mỏng, logic nằm ở `crates/core` có bài thử; CI biên dịch trên cả ba hệ (QD-09); ma trận ở [10](../10-ke-hoach-sprint.md), mục 3 ghi thật mức đã thử | S2–S5 | Theo dõi | 27/12/2026 |
| RR-05 | S3, S4, S5 cùng sửa `engine.rs` và `hyprland.rs` | Cao | Trung bình | S2 tách hai tệp này trước (S2-RUST-07, S2-RUST-08); đổi tệp dùng chung thì theo luật ở [10](../10-ke-hoach-sprint.md), mục 2 | S2 | Mở | 27/12/2026 |
| RR-06 | Trang chat đổi giao diện, mọi người hỏng cùng lúc (L-11) | Chắc chắn | Cao | Từ khóa nút nằm ở ứng dụng (S5), báo có bản mới và kiểm trang thật mỗi ngày (S6) | S5, S6 | Mở | 27/12/2026 |
| RR-07 | Chrome bỏ hoặc đổi `MediaStreamTrackGenerator`, đường âm thanh hỏng | Thấp | Nghiêm trọng | Cách nhận ra và đo lại: [11](../11-dut-tu-va-bo-dem-chromium.md) | — | Theo dõi | 27/12/2026 |
| RR-08 | Nhà cung cấp hạn chế tài khoản vì dùng kiểu này | Chưa rõ | Cao | Nói rõ và xin đồng ý ở màn hình đầu (S5). Xem [06](../06-khao-sat.md) | S5 | Mở | 27/12/2026 |
| RR-S3-01 | Phím và khóa màn hình dựa vào phần riêng của Hyprland: lệnh Lua `hl.bind`, sự kiện `configreloaded`, trường `solitaryBlockedBy`. Bản Hyprland sau có thể đổi | Trung bình | Cao | Không gán được thì báo "chưa hỗ trợ" và còn đường `vbctl`. S6 thử với bản Hyprland mới trước mỗi lần phát hành | S6 | Mở | 27/12/2026 |
| RR-S5-01 | `tauri-plugin-single-instance` 2.5.5 còn dùng `zbus` 5 có lỗ hổng RUSTSEC-2026-0724: chương trình khác chạy dưới cùng tài khoản làm được cho ứng dụng thôi nghe D-Bus, và khi đó mở lần hai không hiện cửa sổ | Thấp | Thấp | Engine đã lên `zbus` 6.9.0. Ngoại lệ ghi ở `deny.toml`; plugin có bản mới thì CI báo để xóa | S6 | Theo dõi | 27/12/2026 |
| RR-S4-01 | Lịch sử không mã hóa: ai mở được tài khoản máy tính này, hoặc chương trình chạy dưới tài khoản đó, đọc được 14 ngày lời nói | Trung bình | Cao | Quyền tệp chỉ cho chủ tài khoản, có lựa chọn không lưu, `PRIVACY.md` nói rõ. Màn hình đầu ở S5 phải nói thêm | S5 | Theo dõi | 27/12/2026 |
