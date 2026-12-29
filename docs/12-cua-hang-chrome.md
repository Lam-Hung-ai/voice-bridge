# Đưa extension lên Chrome Web Store

Mọi thứ cần để điền vào trang nhà phát triển. Quy định đọc ngày 27/12/2026: [ô riêng tư](https://developer.chrome.com/docs/webstore/cws-dashboard-privacy), [dữ liệu người dùng](https://developer.chrome.com/docs/webstore/program-policies/user-data-faq/), [hình ảnh](https://developer.chrome.com/docs/webstore/images).

## 1. Thứ tự làm

1. **Bạn:** mở [tài khoản nhà phát triển](https://developer.chrome.com/docs/webstore/register.md), trả phí một lần.
2. Tôi: `scripts/pack-extension.sh` ra tệp zip trong `target/extension/`.
3. **Bạn:** *Add new item*, tải tệp zip lên, **chưa bấm nộp**. Vào *Package*, bấm *View public key*, gửi tôi khóa đó. Khóa này công khai, gửi được.
4. Tôi: thay `key` trong `ext/manifest.json`, `EXTENSION_ID` trong `crates/engine/src/config.rs`, `EXTENSION` trong `crates/e2e/src/env.rs`, và ID ở [03](03-van-hanh-go-loi.md), mục 1 (L-16).
5. **Bạn:** gỡ bản nạp tay cũ, nạp lại `ext/`. Các trang học lại từ đầu, vài lượt đầu chậm hơn.
6. Điền mục 2 tới 4, để chế độ **Unlisted**, rồi nộp.

Lần sau chỉ cần tăng `version`, đóng gói và tải lên. Đổi cách dùng dữ liệu thì sửa cùng lúc `PRIVACY.md`, chữ trong `ext/_locales/`, và tăng `CONSENT` ở `background.js`, `welcome.js` để extension hỏi lại người dùng.

## 2. Trang giới thiệu

| Ô | Tiếng Anh | Tiếng Việt |
|---|---|---|
| Tên | Voice bridge | Voice bridge |
| Tóm tắt | Lấy từ `ext/_locales/en` | Lấy từ `ext/_locales/vi` |
| Loại | Tools | |

**Mô tả, tiếng Anh**

> Hold a key anywhere on your computer, speak, let go: the text appears at your cursor. Voice bridge uses the dictation button of the web chat you are already signed in to: Claude, Grok, ChatGPT or Gemini.
>
> This extension is the browser half. It needs the free, open source Voice bridge desktop app and does nothing without it.
>
> - Works only in chat windows opened by the app. Your other tabs are left alone.
> - Never sends a chat message.
> - No server, no tracking, no ads. Your voice goes only to the chat provider, under your own account.
>
> Chat providers may restrict accounts used this way. Voice bridge is not affiliated with Anthropic, xAI, OpenAI or Google.
>
> Source code: https://github.com/Lam-Hung-ai/voice-bridge

**Mô tả, tiếng Việt**

> Giữ một phím ở bất kỳ đâu trên máy, nói, nhả ra: chữ hiện ở con trỏ. Voice bridge dùng nút đọc chính tả của trang chat bạn đã đăng nhập sẵn: Claude, Grok, ChatGPT hoặc Gemini.
>
> Tiện ích này là phần chạy trong trình duyệt. Nó cần ứng dụng Voice bridge trên máy, miễn phí và mã nguồn mở; không có ứng dụng thì nó không làm gì.
>
> - Chỉ chạy ở cửa sổ chat do ứng dụng mở. Các tab khác không bị đụng tới.
> - Không bao giờ gửi tin nhắn.
> - Không máy chủ, không theo dõi, không quảng cáo. Giọng nói chỉ được gửi tới trang chat, bằng tài khoản của chính bạn.
>
> Nhà cung cấp trang chat có thể hạn chế tài khoản dùng theo cách này. Voice bridge không liên kết với Anthropic, xAI, OpenAI hay Google.
>
> Mã nguồn: https://github.com/Lam-Hung-ai/voice-bridge

**Hình ảnh:** biểu tượng 128 điểm ảnh đã nằm trong gói. Bắt buộc thêm ít nhất một ảnh chụp 1280x800. **Chưa có**; nên chụp khi giao diện ứng dụng đã xong, còn lần nộp không niêm yết đầu tiên thì chụp trang giới thiệu của extension.

## 3. Ô riêng tư

| Ô | Điền |
|---|---|
| Single purpose | Lets the Voice bridge desktop app use the dictation button of a web chat page: it plays the app's recording into the page and returns the resulting text to the app. |
| `storage` | Remembers which buttons each chat page uses for dictation and how long the page takes, and whether the user has agreed on the welcome page. For the current browser session only, also remembers which tabs the desktop app opened. |
| `alarms` | Reconnects to the desktop app on this computer when the service worker has been stopped. |
| `contentSettings` | Sets the microphone to Allow for a chat page the desktop app has opened, only while the user has made no choice for that site, or after the user presses Allow microphone in the desktop app. The page runs in a hidden window, so its permission prompt cannot be seen. |
| Quyền trên `claude.ai`, `grok.com`, `chatgpt.com`, `gemini.google.com` | These are the four chat pages whose dictation button is used. The scripts exit at once in any tab that was not opened by the desktop app. |
| Remote code | No. All code is in the package. The app sends only audio, short commands from a fixed list, and keywords. |
| Privacy policy | https://github.com/Lam-Hung-ai/voice-bridge/blob/main/PRIVACY.md |

**Loại dữ liệu phải khai:** trang nhà phát triển mới có danh sách chính xác. Theo những gì extension đụng tới thì cần khai **website content** (chữ trong ô nhập) và **personal communications** hoặc loại gần nhất với giọng nói. Khai phải khớp với `PRIVACY.md`.

Ba điều cam kết ở cuối (không bán dữ liệu, không dùng ngoài mục đích chính, không dùng để xét tín dụng) đều đúng với extension.

## 4. Ghi chú cho người duyệt

> The extension needs the Voice bridge desktop app (Linux, Omarchy): https://github.com/Lam-Hung-ai/voice-bridge
> 1. After installing, the welcome page opens. Click "I agree, turn it on".
> 2. Start the app and open a chat page from it. The page opens in its own window with #voice-bridge and a random code in the address; the extension is active only there.
> 3. Hold the dictation key, speak, and release. The text appears at the cursor.
> Without the app, the extension only shows its welcome page.

## 5. Có thể bị hỏi hoặc từ chối vì

| Chỗ | Trả lời |
|---|---|
| Thay `getUserMedia` của trang | Chỉ trong cửa sổ do ứng dụng mở, để trang nhận bản thu của ứng dụng thay cho micro. Đây là chức năng chính |
| Nối tới `127.0.0.1` | Ứng dụng trên cùng máy. Google miễn yêu cầu mã hóa cho đường truyền giữa extension và chương trình trên cùng máy |
| Tự động hóa trang của bên khác | Rủi ro RR-01, RR-08. Bị từ chối vì lý do này thì extension phải nạp bằng tay, và S6 phải đổi |
