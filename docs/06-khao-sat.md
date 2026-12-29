# Khảo sát trước khi xây dựng

Bốn dự án mã nguồn mở được đọc mã ngày 25/12/2026, **chưa chạy thử dự án nào**. Mục đích của tài liệu: biết ai đã làm gì, mượn được gì, và vì sao Voice bridge không xây trên chúng.

## 1. So sánh

| | [MicPipe](https://github.com/herrkaefer/micpipe) | [EchoType](https://github.com/haotool/echotype) | [gpt-transcription](https://github.com/SergeyStepanenko/gpt-transcription) | [chatgpt-web-voice](https://github.com/dyhhhhhh/chatgpt-web-voice) |
|---|---|---|---|---|
| Commit đã đọc | `60df2da` | `5b7ffe2` | `9f61807` | `9eb6152` |
| Cách làm | AppleScript bấm nút trong Chrome | Extension bấm nút | Gửi file tới endpoint nội bộ | Phiên thoại WebRTC |
| Trang | ChatGPT, Gemini | ChatGPT | ChatGPT | ChatGPT |
| Linux | Không | Có | Phải viết lại một phần | Có |
| Đăng nhập | Phiên trình duyệt | Phiên trình duyệt | Chép token, cookie ra file | Chép token |
| Chống bot | Không đụng | Không đụng | Giả dấu vân tay Chrome 136 | Giả dấu vân tay Chrome 136 |
| Giấy phép | GPLv3 | MIT | **Không có** | MIT |

**Vì sao không dùng lại:** mỗi dự án gắn với một trang hoặc một hệ điều hành. Hai dự án sau chép thông tin đăng nhập ra ngoài và giả trình duyệt, vừa dễ hỏng vừa rủi ro cho tài khoản.

## 2. Điều học được từ từng dự án

- **MicPipe**: phải kiểm tra trang đã thật sự ghi âm sau khi bấm. Tác giả đã thử và bỏ CDP (bị Cloudflare bắt xác minh) và headless (không có micro). Cạm bẫy: với Gemini, khi không thấy trạng thái đang ghi, mã của họ bấm nút **gửi**; họ xóa ô nhập bằng cách gán thẳng.
- **EchoType**: xử lý DOM chặt nhất. Chờ chữ đứng yên 520 ms, nhãn đa ngôn ngữ, mã lỗi rõ ràng, có unit test. Đáng mượn ý tưởng nếu cần thêm ngôn ngữ giao diện.
- **gpt-transcription**: endpoint `POST /backend-api/transcribe`, multipart `audio/webm;codecs=opus`. Lưu token và cookie dạng rõ.
- **chatgpt-web-voice**: là hội thoại, mô hình sẽ trả lời. Mặc định **tắt kiểm tra chứng chỉ TLS** trong khi gửi token.

MicPipe là GPLv3 và gpt-transcription không có giấy phép: chỉ tham khảo ý tưởng, **không chép mã**. Voice bridge được viết mới.

**Tham khảo thêm (chỉ xem lướt, không có phần micro):** [MCP-SuperAssistant](https://github.com/srbhptl39/MCP-SuperAssistant) (MIT) có adapter cho hơn mười web chat và selector tải từ xa. [MultAI](https://github.com/Arvid-pku/MultAI) mỗi trang khoảng 90–130 dòng trên một runtime chung, nhưng gỡ header CSP để nhúng iframe, không nên theo.

## 3. Các hướng đã cân nhắc cho đầu vào âm thanh

| Hướng | Kết luận |
|---|---|
| Trang dùng thẳng micro thật | Mất chữ đầu khi trang mở micro chậm; lỗi là mất câu nói |
| Bơm track giả trong trang | Chạy được, nhưng API phi chuẩn, cần nhánh riêng cho Web Speech và iframe |
| **Micro ảo PipeWire** | **Đã chọn** |
| Thay file ở đầu ra `MediaRecorder` | Chỉ hợp một kiểu trang |
| Đính kèm file, nhờ mô hình chép lời | Thành một lượt hỏi đáp, có thể bị sửa hoặc tóm tắt |
| Gọi endpoint nội bộ | Mỗi trang một giao thức, phải xử lý chống bot |

## 4. Trang khác có thể thêm

Mistral có nút đọc chính tả theo [nguồn bên thứ ba](https://www.infina.so/voice-typing-for-mistral-le-chat), có tùy chọn **tự gửi** cần tắt. Perplexity có voice mode, chưa xác nhận nút đọc chính tả. Copilot, Qwen, DeepSeek: chưa rõ. Tất cả đều cần kiểm tra lại trên trang thật.

## 5. Rủi ro pháp lý và dữ liệu

- [Điều khoản của OpenAI](https://openai.com/api/policies/terms/) có nội dung cấm trích xuất kết quả bằng cách tự động; vi phạm có thể bị khóa tài khoản. Mới xem qua trích đoạn, **chưa kiểm tra điều khoản của Anthropic, Google và xAI**. Cần đọc bản hiện hành trước khi mở rộng cho nhóm.
- Không nên dùng tài khoản quan trọng.
- Âm thanh được gửi tới nhà cung cấp. Cần sự đồng ý của người được ghi âm và cân nhắc với nội dung nội bộ.
- Gặp bước xác minh thì dừng cho người dùng xử lý, không tìm cách vượt.

## 6. Phương án dự phòng chưa làm

- **Nhận dạng trên máy** (Whisper, faster-whisper): không tài khoản, không rủi ro điều khoản. Nên có khi dùng hằng ngày.
- **Chrome tự nhận dạng**: `SpeechRecognition.available()` với `processLocally: true` trả `downloadable` cho `vi-VN` trên Chrome 159, và `start(audioTrack)` có kiểm tra tham số. Chưa tải, chưa đo chất lượng.
