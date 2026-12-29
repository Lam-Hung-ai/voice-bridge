# Voice bridge

*[English](README.md)*

Giữ `F9`, nói, nhả ra: chữ hiện ở con trỏ, trong mọi ứng dụng.

Voice bridge dùng nút đọc chính tả của trang chat bạn đã đăng nhập sẵn: Claude, Grok, ChatGPT hoặc Gemini. Không cần khóa API, không tốn phí API. Với Claude và Grok, chữ thường ra sau khi nhả phím 0,6 đến 0,9 giây.

<img src="docs/images/overlay.png" alt="Khung nhỏ hiện lúc đang nói: sóng âm và đồng hồ" width="150">

<img src="docs/images/window.vi.png" alt="Cửa sổ Voice bridge: sẵn sàng, ba trang chat, phím nói và micro" width="420">

*Ảnh chụp dùng dữ liệu mẫu.*

## Đọc trước khi cài

- **Giọng nói của bạn được gửi tới trang chat bạn chọn**, bằng tài khoản của chính bạn, theo chính sách riêng tư của nhà cung cấp đó. Đừng đọc nội dung mật. Không có gì gửi cho chúng tôi: [chính sách riêng tư](PRIVACY.md#chính-sách-riêng-tư).
- **Nhà cung cấp không làm trang chat cho cách dùng này.** Họ có thể hạn chế tài khoản dùng như vậy.
- Voice bridge chỉ bấm nút đọc chính tả, không bao giờ gửi tin nhắn.

## Chạy trên máy nào

| | Đã thử với |
|---|---|
| Hệ điều hành | [Omarchy](https://omarchy.org) 4.6, Hyprland 0.57. **Chưa hỗ trợ màn hình làm việc Linux khác**, trừ Ubuntu ở dưới |
| Ubuntu 22.04 trở lên (GNOME) | **Bản thử.** Đã chạy được trên máy thử sạch; chưa ai dùng trên máy thật |
| Trình duyệt | Chrome và Chromium 159, Brave 1.101 |
| Windows (x64, ARM64) | Đã dùng thật trên Windows 11 x64; ARM64 mới chạy trên máy của CI. Bộ cài chưa ký số |
| macOS (Apple Silicon, Intel) | **Bản thử.** Đã chạy được trên máy của CI; chưa ai dùng trên máy thật |

## Cài

Trên Omarchy:

1. Tải `voice-bridge-…-x86_64.pkg.tar.zst` ở [bản mới nhất](https://github.com/Lam-Hung-ai/voice-bridge/releases/latest), rồi cài:
   ```bash
   sudo pacman -U ~/Downloads/voice-bridge-*.pkg.tar.zst
   ```
2. Mở **Voice bridge** từ menu ứng dụng. Đọc màn hình đầu, chọn trình duyệt và tài khoản bạn hay dùng trang chat, rồi đồng ý.
3. Thêm tiện ích vào đúng trình duyệt và tài khoản đó. Tiện ích chưa có trên Chrome Web Store nên phải nạp tay:
   1. Mở `chrome://extensions`, bật **Developer mode** (Chế độ dành cho nhà phát triển). Cứ để bật; tắt đi thì trình duyệt vô hiệu tiện ích.
   2. Bấm **Load unpacked** (Tải tiện ích đã giải nén), chọn `/usr/share/voice-bridge/extension`.
4. Quay lại Voice bridge. Trang nào ghi **Cần đăng nhập trang này** thì bấm **Đăng nhập**. Tiện ích tự cho phép micro cho các trang này; trang nào bạn đã chặn thì tự bỏ chặn trong trình duyệt.
5. Bấm vào ô **Nói thử** ở trang chính, giữ `F9` rồi nói.

Vài câu đầu trên mỗi trang chậm hơn, vì ứng dụng đang học xem trang đó cần bao lâu.

### Ubuntu (bản thử)

1. Ở [bản mới nhất](https://github.com/Lam-Hung-ai/voice-bridge/releases/latest), tải `voice-bridge-…-ubuntu-amd64.deb`, rồi:
   ```bash
   sudo apt install ~/Downloads/voice-bridge-*-ubuntu-amd64.deb
   ```
2. **Đăng xuất rồi đăng nhập lại một lần**, để GNOME nhận tiện ích của Voice bridge. Sau đó mở **Voice bridge**.
3. Làm tiếp các bước 2 tới 5 ở trên. Dùng Google Chrome bản `.deb`; Chromium bản snap không nạp được tiện ích.

### Windows và macOS

1. Ở [bản mới nhất](https://github.com/Lam-Hung-ai/voice-bridge/releases/latest), tải bộ cài đúng máy bạn (`…-windows-x64-setup.exe`, `…-windows-arm64-setup.exe` hoặc `…-macos-universal.dmg`) **và** `voice-bridge-extension-….zip`.
2. Cài rồi mở ứng dụng. Bản này chưa ký số: trên Windows bấm **More info → Run anyway**; trên macOS vào **System Settings → Privacy & Security → Open Anyway**, rồi cho quyền **Microphone** và **Accessibility**.
3. Giải nén tiện ích vào một thư mục sẽ giữ lại, rồi nạp thư mục đó như bước 3 ở trên.
4. Làm tiếp bước 4 và 5.

## Dùng

| Làm | Để |
|---|---|
| Giữ `F9`, nói, nhả ra | Chèn câu vừa nói vào chỗ con trỏ |
| Chạm `F9` hai lần | Nói rảnh tay; chạm nữa để dừng |
| `Esc` khi đang nói | Hủy. Có nút **Hoàn tác** trong vài giây |
| Mở Voice bridge | Tìm câu cũ, thử lại câu lỗi, đổi phím, micro, ngôn ngữ |

Đóng cửa sổ thì Voice bridge vẫn chạy ngầm. Muốn tắt: **Thoát hẳn** trong phần Cài đặt, hoặc ở khay.

## Khi gặp trục trặc

| Bạn thấy | Làm gì |
|---|---|
| Giữ phím mà không có gì xảy ra | Mở Voice bridge. Phím đang bị chương trình khác dùng thì ở đó có ghi; đổi phím trong phần Cài đặt |
| "Trình duyệt này chưa cài tiện ích Voice bridge" | Làm bước 3 trong đúng trình duyệt **và tài khoản** ghi trên dòng đó |
| "Không thấy nút đọc chính tả" | Bấm **Xem trang** và đóng thông báo trên đó nếu có. Trang không dùng tiếng Việt, Anh hay Trung thì đổi sang tiếng Anh |
| Chữ không hiện ra | Cửa sổ đã đổi trong lúc chờ. Chữ nằm trong clipboard và trong lịch sử |
| Chuyện khác | Bấm **Soạn báo cáo** ở cuối tab **Cài đặt**. Bạn đọc được hết trước khi gửi |

## Cập nhật và gỡ

Có bản mới thì ứng dụng báo. Cài như lần đầu, rồi thoát hẳn Voice bridge, mở lại, và khởi động lại trình duyệt để nó nhận tiện ích mới.

Gỡ: `sudo pacman -R voice-bridge` trên Omarchy, `sudo apt remove voice-bridge` trên Ubuntu, **Settings → Apps** trên Windows, hoặc kéo ứng dụng vào Thùng rác trên macOS; rồi gỡ tiện ích trong trình duyệt. Lịch sử và cài đặt được giữ lại; pacman in ra cách xóa.

## Thêm

Chạy từ mã nguồn và cách hoạt động: [cho người phát triển](docs/13-cho-nguoi-phat-trien.md). Giấy phép: [MIT](LICENSE). Voice bridge không liên kết với Anthropic, xAI, OpenAI hay Google.
