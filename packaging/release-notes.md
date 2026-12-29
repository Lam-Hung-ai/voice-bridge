## Tải tệp nào · Which file

| Máy của bạn · Your computer | Tệp · File |
|---|---|
| Omarchy (Linux, Intel/AMD) | `voice-bridge-…-x86_64.pkg.tar.zst` |
| Ubuntu 22.04 trở lên · or newer (GNOME, Intel/AMD) | `voice-bridge-…-ubuntu-amd64.deb` |
| Windows (Intel/AMD) | `voice-bridge-…-windows-x64-setup.exe` |
| Windows on ARM (Snapdragon) | `voice-bridge-…-windows-arm64-setup.exe` |
| macOS (Apple silicon & Intel) | `voice-bridge-…-macos-universal.dmg` |
| Windows, macOS: **thêm** tiện ích trình duyệt · **also** the browser extension | `voice-bridge-extension-….zip` |

> **Ubuntu và macOS là bản thử:** đã chạy được trên máy của CI, chưa ai dùng trên máy thật. Windows đã dùng thật trên Windows 11 x64; bản ARM64 mới chạy trên máy của CI. Windows và macOS chưa ký số.
> **Ubuntu and macOS are test builds:** they work on CI machines, nobody has used them on a real computer yet. Windows has been used on a real Windows 11 x64 computer; the ARM64 build has only run on CI machines. The Windows and macOS builds are not signed.

## Cài (tiếng Việt)

1. Cài ứng dụng:
   - **Omarchy:** `sudo pacman -U ~/Downloads/voice-bridge-*.pkg.tar.zst`
   - **Ubuntu:** `sudo apt install ~/Downloads/voice-bridge-*-ubuntu-amd64.deb`, rồi **đăng xuất và đăng nhập lại một lần** để GNOME nhận tiện ích. Cần Google Chrome bản `.deb` (Chromium bản snap không nạp được tiện ích).
   - **Windows:** chạy tệp `setup.exe`. Hiện "Windows protected your PC" thì bấm **More info → Run anyway**.
   - **macOS:** mở tệp `.dmg`, kéo **Voice bridge** vào **Applications**, rồi mở. Máy không cho mở thì vào **System Settings → Privacy & Security → Open Anyway**. Máy báo "damaged" thì chạy trong Terminal: `xattr -dr com.apple.quarantine "/Applications/Voice bridge.app"`. Máy hỏi quyền **Microphone** và **Accessibility** thì cho phép.
2. Mở Voice bridge, chọn trình duyệt (Chrome, Chromium, Brave) và tài khoản bạn dùng để chat.
3. Thêm tiện ích vào đúng trình duyệt và tài khoản đó: mở `chrome://extensions`, bật **Developer mode** (cứ để bật), bấm **Load unpacked**, rồi chọn:
   - Omarchy, Ubuntu: thư mục `/usr/share/voice-bridge/extension`
   - Windows, macOS: thư mục giải nén từ `voice-bridge-extension-….zip`. **Đừng xóa thư mục đó.**
4. Đăng nhập trang chat khi ứng dụng nhắc, rồi giữ `F9`, nói, nhả.

## Install (English)

1. Install the app:
   - **Omarchy:** `sudo pacman -U ~/Downloads/voice-bridge-*.pkg.tar.zst`
   - **Ubuntu:** `sudo apt install ~/Downloads/voice-bridge-*-ubuntu-amd64.deb`, then **log out and back in once** so GNOME picks up the helper extension. Use Google Chrome from its `.deb` (the Chromium snap cannot load the extension).
   - **Windows:** run `setup.exe`. If you see "Windows protected your PC", choose **More info → Run anyway**.
   - **macOS:** open the `.dmg`, drag **Voice bridge** to **Applications**, open it. If macOS refuses, go to **System Settings → Privacy & Security → Open Anyway**. If it says "damaged", run in Terminal: `xattr -dr com.apple.quarantine "/Applications/Voice bridge.app"`. Allow **Microphone** and **Accessibility** when asked.
2. Open Voice bridge and pick the browser (Chrome, Chromium, Brave) and account where you use the chat.
3. Add the extension to that browser and account: open `chrome://extensions`, turn on **Developer mode** (leave it on), choose **Load unpacked**, and pick:
   - Omarchy, Ubuntu: `/usr/share/voice-bridge/extension`
   - Windows, macOS: the folder you unzipped from `voice-bridge-extension-….zip`. **Keep that folder.**
4. Sign in to the chat page when the app asks, then hold `F9`, speak, let go.

Kiểm tệp tải về · Check your download: `SHA256SUMS`, hoặc/or `gh attestation verify <tệp> --repo Lam-Hung-ai/voice-bridge`.
