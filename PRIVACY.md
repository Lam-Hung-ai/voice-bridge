# Privacy policy

*[Tiếng Việt ở dưới](#chính-sách-riêng-tư)*

Last updated: 27 December 2026. This policy covers the Voice bridge desktop app and the Voice bridge Chrome extension.

**In short:** your voice goes to the chat provider you chose, under your own account. We have no server, and nothing is sent to us.

## What is used, and where it goes

| Data | Used for | Goes to | Kept |
|---|---|---|---|
| Your voice, only while you hold the dictation key, or until you stop hands-free dictation | Turning speech into text | The chat page the app opened: Claude (Anthropic), Grok (xAI), ChatGPT (OpenAI) or Gemini (Google). If one page fails, the same recording may be sent to another of these pages you have open | On your computer for 1 day, so a failed or unfinished sentence can be tried again. Sentences you cancel are not kept. What the provider keeps is set by their policy |
| The text the page returns | Typing it where your cursor is | The app, the clipboard, and the history on your computer | On your computer for 14 days, so you can find it again. You can choose 1 day, forever, or to keep nothing |
| What was on your clipboard | Putting it back after the text is inserted | Stays in the app on your computer | In memory, until something else is copied or the app closes |
| A draft already in the message box of that chat window | So clearing the box does not lose it | The history on your computer | As long as your text, 14 days unless you change it |
| Which buttons the page uses, and how long it takes | Finding the dictation button faster next time | The extension's own storage in your browser | Until you remove the extension |
| The names of your browsers, and the names, colours and account pictures of their profiles, as the browser keeps them on your computer | Letting you choose where you are signed in | Stays in the app on your computer | Only your choice is saved, in the settings file. Pictures are never copied or written anywhere |
| Timings, for example how long a page took to answer. Never what you said | Measuring speed | A file on your computer | Until you delete it |
| A question to GitHub, once a day: what is the newest version? It contains nothing about you, but GitHub sees your IP address, as any website does | Telling you about new versions. You can turn it off in the settings | GitHub | Set by GitHub's policy |
| The report you can write when something fails: versions, the state of each chat page, and the end of the app's log. Never what you said; your user name, email addresses, home folder, microphone and browser profile names are hidden | Helping to find the problem | Nowhere by itself. You read it, then paste it on GitHub if you want to | Until you close it |

## History on your computer

Recordings and text are kept only on this computer and are never sent to us or synced. Only your user account can open the files, but they are **not encrypted**: a person or program using your account can read them. To turn history off, choose "Do not keep" in the app's settings. That deletes everything already kept, and from then on nothing you say is written to disk, so an unfinished sentence cannot be recovered if the app stops suddenly.

## What the extension does and does not do

- It works only in chat windows opened by the app. Your other tabs are left alone.
- It reads and clears the message box in those windows. It never sends a chat message.
- It opens the microphone in the chat window while you speak, because Chrome otherwise blocks the sound. That sound is thrown away; the chat page only receives the app's recording.
- So that you do not have to answer a prompt in a hidden window, it sets the microphone to **Allow** for a chat site the app opens, if you had not chosen anything for that site. The permission also applies to your own tabs of that site. A site you blocked stays blocked until you press **Allow microphone** for it in the app. When you stop using a site in the app, the permission is taken back and your own choice applies again; removing the extension removes it too.
- It talks to the app only through your own computer (127.0.0.1).
- It does not read passwords or cookies.
- It does nothing until you agree on its welcome page. You can withdraw there at any time.

## What we do not do

We do not collect or sell your data, show ads, or track usage. Your voice is shared only with the chat pages described above. No person working on Voice bridge can hear or read what you dictate.

The use of information received from Google APIs will adhere to the [Chrome Web Store User Data Policy](https://developer.chrome.com/docs/webstore/program-policies/), including the Limited Use requirements.

## Deleting your data

Remove the extension to delete what it stored. On Linux, the app's files are in `~/.local/state/voice-bridge`; what you said is in its `history` folder. Close the app, then delete either one. For what you dictated, use the settings of your account at the chat provider.

## Changes and contact

If the way data is used changes, this page changes and the extension asks for your agreement again. Questions: [open an issue](https://github.com/Lam-Hung-ai/voice-bridge/issues). Issues are public, so please leave out anything private.

---

# Chính sách riêng tư

Cập nhật: 27/12/2026. Áp dụng cho ứng dụng Voice bridge và tiện ích Voice bridge trên Chrome.

**Tóm tắt:** giọng nói của bạn được gửi tới trang chat bạn chọn, bằng tài khoản của chính bạn. Chúng tôi không có máy chủ, và không có gì được gửi cho chúng tôi.

## Dùng dữ liệu gì, gửi đi đâu

| Dữ liệu | Để làm gì | Gửi tới | Giữ bao lâu |
|---|---|---|---|
| Giọng nói, chỉ khi bạn đang giữ phím nói, hoặc tới khi bạn dừng nói rảnh tay | Chuyển thành chữ | Trang chat do ứng dụng mở: Claude (Anthropic), Grok (xAI), ChatGPT (OpenAI) hoặc Gemini (Google). Một trang lỗi thì cùng bản thu đó có thể được gửi tới trang khác trong số này mà bạn đang mở | Trên máy bạn 1 ngày, để thử lại câu bị lỗi hoặc nói dở. Câu bạn đã hủy thì không giữ. Nhà cung cấp giữ bao lâu là theo chính sách của họ |
| Chữ mà trang trả về | Chèn vào chỗ con trỏ | Ứng dụng, clipboard và lịch sử trên máy bạn | Trên máy bạn 14 ngày, để tìm lại. Bạn chọn được 1 ngày, mãi mãi, hoặc không giữ gì |
| Nội dung đang có trên clipboard | Trả lại sau khi chèn chữ | Chỉ ở trong ứng dụng trên máy bạn | Trong bộ nhớ, tới khi bạn sao chép thứ khác hoặc tắt ứng dụng |
| Bản nháp có sẵn trong ô nhập của cửa sổ chat đó | Để khi dọn ô nhập không làm mất | Lịch sử trên máy bạn | Như chữ của bạn, 14 ngày nếu bạn không đổi |
| Trang dùng nút nào, mất bao lâu | Lần sau tìm nút đọc chính tả nhanh hơn | Kho riêng của tiện ích trong trình duyệt | Tới khi bạn gỡ tiện ích |
| Tên các trình duyệt; tên, màu và ảnh đại diện tài khoản của các profile, đúng như trình duyệt đang lưu trên máy bạn | Để bạn chọn nơi mình đã đăng nhập | Ở trong ứng dụng trên máy bạn | Chỉ lưu lựa chọn của bạn, trong tệp cài đặt. Ảnh không được sao chép hay ghi ra đâu cả |
| Số đo thời gian, ví dụ trang trả lời sau bao lâu. Không bao giờ có nội dung nói | Đo tốc độ | Một tệp trên máy bạn | Tới khi bạn xóa |
| Mỗi ngày một câu hỏi tới GitHub: bản mới nhất là bản nào? Câu hỏi không có gì về bạn, nhưng GitHub thấy địa chỉ IP của bạn, như mọi trang web | Báo cho bạn khi có bản mới. Tắt được trong phần Cài đặt | GitHub | Theo chính sách của GitHub |
| Báo cáo bạn có thể soạn khi gặp lỗi: các phiên bản, tình trạng từng trang chat, và phần cuối nhật ký của ứng dụng. Không bao giờ có câu bạn nói; tên tài khoản, địa chỉ email, thư mục nhà, tên micro và tên profile trình duyệt đã được che | Để tìm ra lỗi | Không tự gửi đi đâu. Bạn đọc, rồi tự dán lên GitHub nếu muốn | Tới khi bạn đóng nó |

## Lịch sử trên máy bạn

Bản thu và chữ chỉ nằm trên máy này, không bao giờ gửi cho chúng tôi hay đồng bộ đi đâu. Chỉ tài khoản của bạn mở được các tệp đó, nhưng chúng **không được mã hóa**: người hoặc chương trình dùng tài khoản của bạn vẫn đọc được. Muốn tắt, chọn "Không lưu" trong phần Cài đặt của ứng dụng. Khi đó mọi thứ đã giữ bị xóa, và từ đó không có gì bạn nói được ghi ra đĩa, nên ứng dụng tắt đột ngột thì không khôi phục được câu đang nói dở.

## Tiện ích làm gì và không làm gì

- Chỉ chạy ở cửa sổ chat do ứng dụng mở. Các tab khác của bạn không bị đụng tới.
- Đọc và dọn ô nhập ở những cửa sổ đó. Không bao giờ gửi tin nhắn.
- Mở micro trong cửa sổ chat khi bạn đang nói, vì nếu không Chrome sẽ chặn âm thanh. Tiếng đó bị bỏ đi; trang chat chỉ nhận bản thu của ứng dụng.
- Để bạn khỏi phải trả lời hộp thoại trong một cửa sổ ẩn, tiện ích đặt quyền micro thành **Cho phép** cho trang chat mà ứng dụng mở, nếu bạn chưa chọn gì cho trang đó. Quyền này áp dụng cả cho tab bạn tự mở của trang ấy. Trang bạn đã chặn vẫn bị chặn, tới khi bạn bấm **Cho phép micro** cho trang đó trong ứng dụng. Thôi dùng một trang trong ứng dụng thì quyền được trả lại, lựa chọn cũ của bạn có hiệu lực trở lại; gỡ tiện ích cũng hết quyền.
- Chỉ nói chuyện với ứng dụng ngay trên máy bạn (127.0.0.1).
- Không đọc mật khẩu hay cookie.
- Không làm gì cho tới khi bạn đồng ý ở trang giới thiệu. Bạn rút lại ở đó lúc nào cũng được.

## Chúng tôi không làm gì

Không thu thập hay bán dữ liệu của bạn, không quảng cáo, không theo dõi việc sử dụng. Giọng nói chỉ được gửi tới các trang chat nêu ở trên. Không ai làm Voice bridge nghe hay đọc được những gì bạn nói.

Việc dùng thông tin nhận từ API của Google tuân theo [Chính sách dữ liệu người dùng của Chrome Web Store](https://developer.chrome.com/docs/webstore/program-policies/), gồm cả yêu cầu Limited Use.

## Xóa dữ liệu

Gỡ tiện ích là xóa hết những gì nó lưu. Trên Linux, tệp của ứng dụng ở `~/.local/state/voice-bridge`; những gì bạn nói nằm trong thư mục con `history`. Tắt ứng dụng rồi xóa thư mục nào tùy bạn. Những gì bạn đã nói thì xóa trong phần cài đặt tài khoản ở trang chat.

## Thay đổi và liên hệ

Cách dùng dữ liệu thay đổi thì trang này được sửa, và tiện ích sẽ hỏi lại bạn. Thắc mắc: [mở một issue](https://github.com/Lam-Hung-ai/voice-bridge/issues). Issue là công khai, nên đừng ghi điều riêng tư vào đó.
