# Privacy policy

*[Tiếng Việt ở dưới](#chính-sách-riêng-tư)*

Last updated: 27 December 2026. This policy covers the Voice bridge desktop app and the Voice bridge Chrome extension.

**In short:** your voice goes to the chat provider you chose, under your own account. We have no server, and nothing is sent to us.

## What is used, and where it goes

| Data | Used for | Goes to | Kept |
|---|---|---|---|
| Your voice, only while you hold the dictation key, or until you stop hands-free dictation | Turning speech into text | The chat page the app opened: Claude (Anthropic), Grok (xAI), ChatGPT (OpenAI) or Gemini (Google). If one page fails, the same recording may be sent to another of these pages you have open | In the app's memory until the next recording or until the app closes. What the provider keeps is set by their policy |
| The text the page returns | Typing it where your cursor is | The app and the clipboard on your computer | Not saved to disk |
| What was on your clipboard | Putting it back after the text is inserted | Stays in the app on your computer | In memory, until something else is copied or the app closes |
| A draft already in the message box of that chat window | So clearing the box does not lose it | A file on your computer | Until you delete it |
| Which buttons the page uses, and how long it takes | Finding the dictation button faster next time | The extension's own storage in your browser | Until you remove the extension |
| Timings, for example how long a page took to answer. Never what you said | Measuring speed | A file on your computer | Until you delete it |

## What the extension does and does not do

- It works only in chat windows opened by the app. Your other tabs are left alone.
- It reads and clears the message box in those windows. It never sends a chat message.
- It opens the microphone in the chat window while you speak, because Chrome otherwise blocks the sound. That sound is thrown away; the chat page only receives the app's recording.
- It talks to the app only through your own computer (127.0.0.1).
- It does not read passwords or cookies.
- It does nothing until you agree on its welcome page. You can withdraw there at any time.

## What we do not do

We do not collect or sell your data, show ads, or track usage. Your voice is shared only with the chat pages described above. No person working on Voice bridge can hear or read what you dictate.

The use of information received from Google APIs will adhere to the [Chrome Web Store User Data Policy](https://developer.chrome.com/docs/webstore/program-policies/), including the Limited Use requirements.

## Deleting your data

Remove the extension to delete what it stored. On Linux, the app's files are in `~/.local/state/voice-bridge`; delete that folder. For what you dictated, use the settings of your account at the chat provider.

## Changes and contact

If the way data is used changes, this page changes and the extension asks for your agreement again. Questions: [open an issue](https://github.com/Lam-Hung-ai/voice-bridge/issues). Issues are public, so please leave out anything private.

---

# Chính sách riêng tư

Cập nhật: 27/12/2026. Áp dụng cho ứng dụng Voice bridge và tiện ích Voice bridge trên Chrome.

**Tóm tắt:** giọng nói của bạn được gửi tới trang chat bạn chọn, bằng tài khoản của chính bạn. Chúng tôi không có máy chủ, và không có gì được gửi cho chúng tôi.

## Dùng dữ liệu gì, gửi đi đâu

| Dữ liệu | Để làm gì | Gửi tới | Giữ bao lâu |
|---|---|---|---|
| Giọng nói, chỉ khi bạn đang giữ phím nói, hoặc tới khi bạn dừng nói rảnh tay | Chuyển thành chữ | Trang chat do ứng dụng mở: Claude (Anthropic), Grok (xAI), ChatGPT (OpenAI) hoặc Gemini (Google). Một trang lỗi thì cùng bản thu đó có thể được gửi tới trang khác trong số này mà bạn đang mở | Trong bộ nhớ của ứng dụng tới lượt nói sau hoặc tới khi tắt ứng dụng. Nhà cung cấp giữ bao lâu là theo chính sách của họ |
| Chữ mà trang trả về | Chèn vào chỗ con trỏ | Ứng dụng và clipboard trên máy bạn | Không ghi ra đĩa |
| Nội dung đang có trên clipboard | Trả lại sau khi chèn chữ | Chỉ ở trong ứng dụng trên máy bạn | Trong bộ nhớ, tới khi bạn sao chép thứ khác hoặc tắt ứng dụng |
| Bản nháp có sẵn trong ô nhập của cửa sổ chat đó | Để khi dọn ô nhập không làm mất | Một tệp trên máy bạn | Tới khi bạn xóa |
| Trang dùng nút nào, mất bao lâu | Lần sau tìm nút đọc chính tả nhanh hơn | Kho riêng của tiện ích trong trình duyệt | Tới khi bạn gỡ tiện ích |
| Số đo thời gian, ví dụ trang trả lời sau bao lâu. Không bao giờ có nội dung nói | Đo tốc độ | Một tệp trên máy bạn | Tới khi bạn xóa |

## Tiện ích làm gì và không làm gì

- Chỉ chạy ở cửa sổ chat do ứng dụng mở. Các tab khác của bạn không bị đụng tới.
- Đọc và dọn ô nhập ở những cửa sổ đó. Không bao giờ gửi tin nhắn.
- Mở micro trong cửa sổ chat khi bạn đang nói, vì nếu không Chrome sẽ chặn âm thanh. Tiếng đó bị bỏ đi; trang chat chỉ nhận bản thu của ứng dụng.
- Chỉ nói chuyện với ứng dụng ngay trên máy bạn (127.0.0.1).
- Không đọc mật khẩu hay cookie.
- Không làm gì cho tới khi bạn đồng ý ở trang giới thiệu. Bạn rút lại ở đó lúc nào cũng được.

## Chúng tôi không làm gì

Không thu thập hay bán dữ liệu của bạn, không quảng cáo, không theo dõi việc sử dụng. Giọng nói chỉ được gửi tới các trang chat nêu ở trên. Không ai làm Voice bridge nghe hay đọc được những gì bạn nói.

Việc dùng thông tin nhận từ API của Google tuân theo [Chính sách dữ liệu người dùng của Chrome Web Store](https://developer.chrome.com/docs/webstore/program-policies/), gồm cả yêu cầu Limited Use.

## Xóa dữ liệu

Gỡ tiện ích là xóa hết những gì nó lưu. Trên Linux, tệp của ứng dụng ở `~/.local/state/voice-bridge`; xóa thư mục đó. Những gì bạn đã nói thì xóa trong phần cài đặt tài khoản ở trang chat.

## Thay đổi và liên hệ

Cách dùng dữ liệu thay đổi thì trang này được sửa, và tiện ích sẽ hỏi lại bạn. Thắc mắc: [mở một issue](https://github.com/Lam-Hung-ai/voice-bridge/issues). Issue là công khai, nên đừng ghi điều riêng tư vào đó.
