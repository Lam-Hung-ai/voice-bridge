# Quyết định và câu hỏi

Quyết định trước ngày 27/12/2026 nằm ở [08](../08-muc-tieu-ung-dung-desktop.md). Muốn đổi một quyết định đã chốt thì thêm mục mới ghi "thay cho QD-xx", rồi đổi trạng thái mục cũ. Luật chung: [README](README.md).

## Quyết định

| Mã | Ngày | Quyết định | Vì sao | Trạng thái |
|---|---|---|---|---|
| QD-01 | 27/12/2026 | Kế hoạch 9 sprint: thêm "Ứng dụng tự chạy" và "Phát hành bản Linux" | Kế hoạch cũ công khai ở sprint 4 nhưng đồ phát hành lại ở sprint 6 | Chốt |
| QD-02 | 27/12/2026 | Giao diện có tiếng Việt và tiếng Anh | Công khai cho người lạ | Chốt |
| QD-03 | 27/12/2026 | Bản Linux đầu tiên chỉ hỗ trợ Omarchy | Mới chạy thử ở đó | Chốt |
| QD-04 | 27/12/2026 | Chọn được trình duyệt nhân Chromium, không chỉ Chrome | Người dùng yêu cầu | Chốt |
| QD-05 | 27/12/2026 | Agent không dựng máy ảo Windows; người dùng tự thử trên máy của mình | Người dùng yêu cầu | Chốt |
| QD-06 | 27/12/2026 | **Làm cho cả Linux, Windows và macOS.** Hiện chưa có máy Windows, macOS để thử, nhưng mã vẫn phải viết cho cả ba ngay trong từng sprint | Người dùng yêu cầu. Để dồn tới cuối thì phải viết lại phần chung | Chốt |
| QD-07 | 27/12/2026 | Mỗi sprint một tệp, một vùng mã, một nhánh; báo lỗi cho nhau qua `docs/nhat-ky/` | Người dùng yêu cầu | Chốt |
| QD-08 | 27/12/2026 | S3, S4, S5 chạy song song sau khi S2 chốt hợp đồng chung | Ba phần này chỉ dựa vào S2, không dựa vào nhau | Đề xuất |
| QD-09 | 27/12/2026 | CI kiểm mã trên máy Windows và macOS của GitHub: biên dịch, lint, bài thử đơn vị | Không có cách nào khác kiểm vỏ Tauri cho macOS khi không có máy (L-27). [Miễn phí cho kho công khai](https://docs.github.com/en/billing/concepts/product-billing/github-actions). Không thay được việc thử thật | Chốt |
| QD-10 | 27/12/2026 | Trình duyệt ở bản đầu: Chrome, Chromium, Brave. Gói cài chỉ cho Arch, `.deb` để sau. Máy không dùng tiếng Việt thì hiện tiếng Anh | Máy của người dùng có sẵn ba trình duyệt; Omarchy dựa trên Arch | Đề xuất |
| QD-11 | 27/12/2026 | Mã phải theo [hướng dẫn Tauri](../TAURI2_PRODUCTION_ENGINEERING_GUIDE.md); tham khảo được mã của Handy. Bảng tra: [09](../09-khung-ung-dung-desktop.md), mục 7 và 8 | Người dùng yêu cầu | Chốt |
| QD-12 | 27/12/2026 | Biểu tượng là cây cầu treo với sóng giọng nói, dùng chung cho ứng dụng và extension | Người dùng yêu cầu có cây cầu | Chốt |
| QD-13 | 27/12/2026 | Từ sprint 2, mọi tên trong mã là tiếng Anh chuẩn; tài liệu viết tiếng Việt với thuật ngữ chuyên ngành tiếng Anh. Chi tiết: `AGENTS.md`, luật 15 | Người dùng yêu cầu | Chốt |
| QD-14 | 27/12/2026 | Khóa JSON của engine, extension và số đo đổi hết sang tiếng Anh; bản Rust và bản Python không gọi chéo được nữa | Người dùng trả lời Q-06. Chưa yêu cầu xóa bản Python, nên nó vẫn được giữ | Chốt |
| QD-15 | 27/12/2026 | CI đạt hết thì agent tự gộp PR rồi làm tiếp sprint sau. Chất lượng hơn số lượng: sai thì sửa, không lách bài thử | Người dùng yêu cầu | Chốt |
| QD-16 | 27/12/2026 | Gộp PR **không đợi macOS**. macOS chạy trên `main` sau khi gộp; hỏng thì ghi thành lỗi mở, và sửa hết trước khi phát hành bản macOS. Linux, Windows, bảo mật và SonarCloud vẫn bắt buộc đạt | Người dùng quyết. GitHub hiếm máy macOS: một lượt 16 phút thì 10 phút là đợi máy. Chưa ai dùng bản macOS | Chốt |
| QD-17 | 28/12/2026 | **Cả bốn trang chat phải đăng nhập trước khi dùng.** Chưa đăng nhập thì báo ngay cho người dùng, không dùng kiểu khách, không cố lách giới hạn của trang | Người dùng yêu cầu: đó là việc người dùng phải làm, ứng dụng không xử lý thay được | Chốt |
| QD-18 | 28/12/2026 | **Mỗi bản phát hành có bộ cài cho các hệ và kiến trúc CPU phổ biến:** Arch x86_64, Windows x64 và ARM64, macOS universal. Windows, macOS ghi rõ là bản thử tới khi có người dùng trên máy thật; chưa ký số. Linux khác Omarchy chưa đóng gói, vì ứng dụng chưa chạy ở đó (QD-03) | Người dùng yêu cầu người khác cài được dễ dàng | Chốt |
| QD-19 | 28/12/2026 | **Hỗ trợ Ubuntu GNOME từ 22.04**, bằng gói `.deb` và một tiện ích GNOME Shell của ta. Thay phần "chỉ Omarchy" của QD-03, QD-18 và "`.deb` để sau" của QD-10 | Người dùng yêu cầu. GNOME không cho ứng dụng thường nghe phím, giấu cửa sổ hay dán chữ, nên việc đó phải nằm trong GNOME Shell | Chốt |
| QD-20 | 29/12/2026 | **Công bố `v0.1.0` kèm cả `.dmg` macOS dạng bản thử**, khi L-S8-04 và L-S5-07 còn mở (thay phần "sửa hết trước khi phát hành bản macOS" của QD-16, chỉ cho bản này). Đồng ý ngoại lệ RUSTSEC-2026-0724 | Người dùng yêu cầu công bố sau khi được báo cả hai điểm | Chốt |
| QD-S3-01 | 27/12/2026 | Trên Hyprland nghe phím bằng giao thức gốc `hyprland_global_shortcuts_v1`, không dùng `ashpd` | Cổng `GlobalShortcuts` chỉ bọc quanh đúng giao thức này mà vẫn không tự gán phím. Đi thẳng thì ít thư viện hơn và có giờ của từng phím. KDE, GNOME làm sau sẽ cần cổng | Đề xuất |
| QD-S3-02 | 27/12/2026 | Không giành phím người dùng đã gán; nói rõ ai đang giữ và tự nhận khi phím được thả ra | Lặng lẽ đè lên phím của người khác là hỏng thứ họ đang dùng | Đề xuất |
| QD-S3-03 | 27/12/2026 | Windows, macOS giữ chữ trên clipboard 2 giây cố định, thay vì chép cơ chế `paste_tx` của Handy | Chromium luôn dò trước, nên biết lúc đọc rồi vẫn phải đợi chừng ấy. Đổi lại bớt khoảng 600 dòng `unsafe` không ai chạy thử được bây giờ. Thiếu: không biết khi nào không có ô nhận chữ. S7 xét lại trên máy thật | Đề xuất |
| QD-S3-04 | 27/12/2026 | `unsafe` chỉ được có trong `crates/native` | Lớp nổi GTK và vài câu hỏi với Windows, macOS không có thư viện an toàn nào; các crate khác vẫn cấm hẳn | Đề xuất |
| QD-S4-01 | 27/12/2026 | Khôi phục câu nói dở thì để chữ ở clipboard, không tự dán. Thử lại từ màn hình lịch sử thì chỉ cập nhật chữ ở đó | Lúc bấm, người dùng có thể đang ở cửa sổ khác lúc nói. Dán nhầm tệ hơn phải bấm dán | Đề xuất |
| QD-S4-02 | 27/12/2026 | Câu đã hủy và cú chạm nhầm thì không giữ lại gì. Chỉ còn trong bộ nhớ để hoàn tác | Hủy là người dùng nói không muốn câu đó | Đề xuất |
| QD-S4-03 | 27/12/2026 | Câu chưa có chữ hết hạn cùng lúc với âm thanh của nó: 1 ngày | Hết âm thanh thì không thử lại được nữa, giữ dòng đó chỉ thêm rối | Đề xuất |

## Câu hỏi chờ người dùng

| Mã | Chặn | Câu hỏi | Đề xuất | Trả lời |
|---|---|---|---|---|
| Q-01 | Đóng S0 | Các câu nói bằng F9 từ tối 26/12 có ra đúng chữ không? | | Dùng ổn định trên Omarchy và Windows (29/12/2026) |
| Q-02 | S1, phần Store | Đã mở tài khoản nhà phát triển Chrome Web Store chưa? | | |
| Q-03 | S7 | Khi nào có máy Windows, máy Mac để thử? | Chưa có thì S0 tới S6 vẫn chạy bình thường | Có Windows 11, dùng thật từ 28/12/2026. Chưa có máy Mac |
| Q-04 | S8 | Có công khai bản Windows, macOS khi chưa ai chạy thử trên máy thật không? | Không. Biên dịch được chưa có nghĩa là chạy được |Có bộ cài, ghi rõ là bản thử; bấm công bố vẫn là chủ dự án (QD-18) |
| Q-05 | S8, macOS | Có mở tài khoản Apple Developer (trả phí hằng năm) không? | Quyết khi S7 đạt trên máy Mac. Không có thì macOS cảnh báo khi mở ứng dụng | |
| Q-06 | S2-RUST-09, phần khóa JSON | Đổi khóa JSON của engine sang tiếng Anh thì bản Python dự phòng không gọi chéo với bản Rust được nữa. Có đổi không? | Đổi | Đổi luôn (QD-14) |
| Q-07 | Không chặn gì | Xóa bản Python dự phòng (`daemon.py`, `voice_bridge.py`, `test/run.py`, `test/server.py`) khi nào? | Sau khi dùng ứng dụng ổn một ngày | |
| Q-08 | S5, màn hình lịch sử | Có thêm nút xóa **từng câu** trong lịch sử không? Kế hoạch chưa có; nay muốn xóa một câu lỡ nói ra điều riêng tư thì phải đợi hết hạn hoặc xóa hết | Có, một nút cho mỗi câu | |
