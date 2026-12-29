# Thử Voice bridge trên Windows và macOS

Khoảng 30 phút, không cần biết lập trình. **Bản Windows mới được dùng thật trên một máy Windows 11; bản macOS chưa ai dùng thật**, nên chỗ nào không chạy chính là điều cần biết. Cứ ghi lại rồi làm bước tiếp theo.

**Trước khi thử:** giọng bạn được gửi tới trang chat bạn chọn, bằng tài khoản của bạn. Đừng nói điều riêng tư trong lúc thử. Bạn cần một máy có micro, có Google Chrome, và đã có tài khoản ở ít nhất một trong Claude, ChatGPT, Gemini, Grok.

Người gửi cho bạn đường tải (trang Releases, hoặc artifact của một lượt chạy `release.yml`). Lấy **hai** thứ: bộ cài đúng máy bạn (`…-windows-x64-setup.exe`; máy Windows chip ARM thì `…-windows-arm64-setup.exe`; Mac thì `…-macos-universal.dmg`) và `voice-bridge-extension-….zip`. Giải nén tệp zip vào một thư mục **sẽ giữ lại** (ví dụ `Tài liệu\voice-bridge-thu`).

## 1. Cài

**Windows:** bấm đúp tệp `…-setup.exe`. Nếu hiện khung xanh "Windows protected your PC": bấm **More info**, rồi **Run anyway**.

**macOS:** mở tệp `.dmg`, kéo **Voice bridge** vào **Applications**, rồi mở. Nếu máy không cho mở: vào **System Settings → Privacy & Security**, kéo xuống, bấm **Open Anyway**. Nếu máy báo ứng dụng "damaged": mở **Terminal**, dán dòng này rồi Enter, sau đó mở lại:

```bash
xattr -dr com.apple.quarantine "/Applications/Voice bridge.app"
```

## 2. Thiết lập

1. Mở **Voice bridge**, đọc màn hình "Trước khi bắt đầu", chọn trình duyệt và tài khoản bạn dùng để chat, bấm **Đồng ý và bắt đầu**.
2. Trong đúng trình duyệt và tài khoản đó, mở `chrome://extensions`, bật **Developer mode** (và để nguyên), bấm **Load unpacked**, chọn thư mục đã giải nén (thư mục có tệp `manifest.json`). Đừng xóa thư mục đó.
3. Trong Voice bridge, trang nào ghi **Cần đăng nhập trang này** thì bấm **Đăng nhập** và đăng nhập. Trình duyệt hỏi quyền micro thì cho phép.
4. **Chỉ macOS:** máy hỏi quyền **Microphone** và **Accessibility** (Trợ năng) thì cho phép, trong **System Settings → Privacy & Security**.

## 3. Thử

Phím nói là `F9`. Máy xách tay có thể phải giữ thêm `Fn`.

Ghi **Đạt** hoặc **Không** vào từng dòng, kèm vài chữ nếu không đạt.

| # | Làm gì | Đúng ra phải thấy | Kết quả |
|---|---|---|---|
| 1 | Mở Voice bridge, đợi 1 phút | Trang đã đăng nhập ghi **Sẵn sàng**, không cửa sổ chat nào hiện ra | |
| 2 | Bấm vào ô **Nói thử**, giữ `F9`, nói một câu, nhả | Có khung nhỏ với sóng âm lúc đang nói; nhả ra là có chữ, **đủ cả từ đầu và từ cuối** | |
| 3 | Mở Notepad (Windows) hoặc TextEdit (macOS), nói một câu như trên | Chữ hiện đúng chỗ con trỏ | |
| 4 | Chạm `F9` hai lần nhanh, nói hai câu, chạm một lần | Ra cả hai câu | |
| 5 | Giữ `F9`, đang nói thì bấm `Esc` | Hủy, không có chữ; khung nhỏ mời **Hoàn tác** | |
| 6 | Sao chép một đoạn chữ bất kỳ, rồi nói một câu vào Notepad / TextEdit, rồi dán (`Ctrl+V` / `Cmd+V`) | Dán ra **đoạn đã sao chép lúc đầu**, không phải câu vừa nói | |
| 7 | Giữ `F9` và nói, giữa chừng khóa màn hình (`Win+L` / `Ctrl+Cmd+Q`), mở lại | Đèn hay biểu tượng micro đã tắt; câu đó không tự dán vào đâu | |
| 8 | Chỉ Windows: mở Notepad bằng **Run as administrator**, nói một câu | Không dán được cũng được, nhưng chữ phải nằm trong clipboard | |
| 9 | Thoát hẳn bằng biểu tượng ở khay (Windows) hoặc thanh menu (macOS) | Ứng dụng và các cửa sổ chat ẩn đều đóng | |

### Từng trang chat

Với **mỗi** trang bạn có tài khoản: trong Voice bridge, bấm mũi tên lên cho trang đó đứng đầu, rồi nói 5 câu ngắn vào ô **Nói thử**. Ghi số câu ra đủ chữ, và thời gian chờ ước chừng.

| Trang | Số câu đủ chữ (trên 5) | Nhả phím đến lúc có chữ | Ghi chú |
|---|---|---|---|
| Claude | | | |
| ChatGPT | | | |
| Gemini | | | |
| Grok | | | |

Trên Windows, Gemini cần để ý kỹ hơn: cửa sổ của nó được giấu theo cách riêng, mới thử với trang giả. Ghi lại nó có ra chữ không, và ở góc trên bên trái màn hình có thấy gì lạ không.

## 4. Gửi lại

1. Hai bảng trên, đã điền.
2. Máy gì, phiên bản Windows hay macOS nào, trình duyệt nào.
3. Cuối cửa sổ Voice bridge, mục **Báo lỗi** → **Soạn báo cáo…**, đọc qua rồi chép gửi kèm. Báo cáo không có những câu bạn đã nói.

## 5. Gỡ

Thoát ứng dụng. Windows: **Settings → Apps → Voice bridge → Uninstall**. macOS: kéo ứng dụng vào Thùng rác. Rồi vào `chrome://extensions` gỡ Voice bridge.
