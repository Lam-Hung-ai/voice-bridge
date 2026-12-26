# Ứng dụng desktop: mục tiêu và quyết định

Ghi những gì đã thống nhất ngày 26/12/2026, trước khi viết mã. Mục 1–7 **đã chốt**. Mục 8–9 là kế hoạch, được đổi khi làm thấy cần. Mục 10 **chưa chốt**, phải hỏi trước khi làm.

## 1. Mục tiêu

> Giữ một phím ở bất kỳ đâu, nói, nhả ra là có chữ. Nguồn nhận dạng là tài khoản chat AI người dùng đã đăng nhập sẵn trong trình duyệt của họ.

Người dùng cần ba điều: nói là ra chữ, không mất câu đã nói, không phải học cách dùng.

**Khác Wispr Flow:** không thuê bao thứ hai, không API key, tự chuyển trang khi một trang lỗi.

**Bản đầu cho người khác dùng đạt khi:**
- Cài xong và nói được câu đầu trong 5 phút, không dùng dòng lệnh.
- Khung nổi hiện gần như ngay khi nhấn phím; có chữ trong khoảng 1 giây với Claude và Grok.
- Qua hết tiêu chí bắt buộc ở mục 7.

**Chưa làm ở bản đầu:** Firefox, di động, ghi chép cuộc họp, đồng bộ đám mây, làm sạch văn bản bằng AI, nhận dạng trên máy, chữ hiện dần khi đang nói (ChatGPT và Gemini không có).

## 2. Trình duyệt và tài khoản

- **Mặc định dùng profile sẵn có.** Không phải đăng nhập lại; chọn profile nào là dùng tài khoản đó, kể cả gói trả phí. "Đăng nhập riêng cho ứng dụng này" là lựa chọn phụ.
- Màn hình đầu hỏi **"Bạn đang dùng Claude ở đâu?"**, không nhắc chữ "profile". Máy chỉ có một profile thì tự chọn.
- Không đọc mật khẩu hay cookie. Không sao chép phiên đăng nhập giữa các profile.
- Trang chat mở bằng `--app`; mở kiểu thường thì người dùng tắt rồi mở lại Chrome bị mất tab cũ ([04](04-kinh-nghiem.md), mục Chrome).
- Trên Windows và macOS, Chrome bắt người dùng tự xác nhận cài extension. Giao diện phải dẫn họ qua bước này.

## 3. Đưa âm thanh vào trang

- **Windows, macOS:** bơm thẳng trong trang (`WEBSTT_INPUT=page`, [02](02-thiet-ke-chi-tiet.md), mục 2), để không phải cài driver âm thanh.
- **Linux:** giữ micro ảo PipeWire.
- Ứng dụng luôn tự thu micro và giữ bản thu. Trang chat không chạm micro thật.

Bản thử đã chạy trên Claude, ChatGPT, Gemini, chỉ trên Linux ([07](07-nhat-ky-cai-tien.md)).

## 4. Nguồn nhận dạng

Người dùng thấy **nguồn** (trang chat + tài khoản), không thấy tab hay extension.

| Trạng thái | Người dùng thấy | Ứng dụng làm |
|---|---|---|
| Sẵn sàng | Chấm xanh | |
| Đang mở | Chấm xám | Chờ |
| Cần đăng nhập | Nút "Đăng nhập" | Hiện đúng cửa sổ đó, xong thì ẩn |
| Đang lỗi | Lý do ngắn | Dùng nguồn dự phòng, thử lại sau |

- Mở sẵn **một nguồn chính và một nguồn dự phòng**. Thêm nguồn thứ hai thì dự phòng tự bật.
- Chrome tắt hoặc cửa sổ chat bị đóng: **không tự mở lại ngay**. Nhấn phím nói thì mở ngầm, khung nổi báo "Đang mở Claude…". Bản thu bắt đầu từ lúc nhấn nên không mất lời.
- Bên dưới nhớ nguồn theo **cặp (profile, trang)** ngay từ đầu. Giao diện thêm hai tài khoản cho cùng một trang để sau.
- Thứ tự mặc định: Claude, Grok, ChatGPT, Gemini; kéo thả để đổi. Nguồn vừa lỗi lùi xuống cuối 10 phút.

## 5. Phím và khung nổi

### Phím: một phím cho cả hai cách

| Người dùng làm | Kết quả |
|---|---|
| Giữ phím, nói, nhả | Ra chữ. Đây là cách dùng chính |
| Chạm **hai lần** trong 0,5 giây | Nói rảnh tay; chạm lần nữa để dừng và ra chữ |
| Chạm một lần (giữ dưới 0,3 giây) | Bỏ qua. Vài lần đầu nhắc "Giữ phím để nói", sau đó không nhắc |
| `Esc` hoặc nút ✕ | Hủy |
| Bấm "Hoàn tác" sau khi hủy | Nhận dạng câu vừa hủy |

- **Thu ngay từ lần nhấn đầu**, chưa cần biết là giữ hay chạm.
- Mọi lần nhấn và nhả vào **một hàng đợi**, tính giờ từ lúc phím thật sự đổi trạng thái, không phải lúc xử lý tới. Nếu không, chạm nhanh thì lệnh nhả tới trước khi lượt kịp bắt đầu, và micro cứ mở.
- Chống rung như Handy: bỏ qua lần nhấn cách nhau dưới 30 ms, đợi 50 ms sau khi nhả.
- Tối đa 10 phút mỗi lượt, báo trước 1 phút.
- Nói câu sau khi câu trước đang xử lý vẫn được, như hiện nay.
- Ngưỡng tính bằng mili giây không đưa vào giao diện.
- `Esc` trên Hyprland: phải thử. Handy tắt nó trên Linux vì không ổn định, Wispr Flow và Superwhisper thì có. Nút ✕ luôn có để dự phòng.

Vì sao chạm hai lần: chạm một lần thì lỡ quệt vào phím là micro mở mà không hay biết.

### Khung nổi

```
Đang nghe      ( ▂▅▇▃▆▂  0:07 )
Nói rảnh tay   ( ▂▅▇▃▆▂  0:07   ✕  ✓ )
Đang xử lý     ( ◌  Đang chuyển thành chữ )
Đang mở trang  ( ◌  Đang mở Claude… )
Đã hủy         ( Đã hủy   Hoàn tác )
Lỗi            ( !  Claude không phản hồi   Thử lại )
```

- Ở giữa cạnh dưới màn hình, **không bao giờ chiếm focus**.
- Hiện ngay khi nhấn; sóng âm chỉ nhảy khi micro thật sự có tiếng.
- Xong thì biến mất luôn, không báo thành công.
- Lỗi và "Đã hủy" ở lại vài giây. "Thử lại" và "Hoàn tác" dùng bản thu cũ, không phải nói lại.
- Chữ dán vào cửa sổ đang dùng lúc kết thúc câu. Cửa sổ đã đổi thì không dán, báo "Chữ đã nằm trong clipboard".

## 6. Lịch sử và cài đặt

### Lịch sử

- **Chỉ trên máy**, chỉ tài khoản của người dùng đọc được. Không đồng bộ. Không mã hóa, và nói thật điều đó nếu được hỏi.
- **Chữ giữ 14 ngày. Âm thanh giữ 1 ngày**, chỉ để thử lại khi sai hoặc lỗi.
- Âm thanh ghi ra đĩa **ngay khi đang nói**. Ứng dụng tắt giữa chừng thì lần mở sau hỏi "Khôi phục câu đang nói dở?".
- Câu lỗi vẫn vào lịch sử, phần chữ trống, có nút thử lại.
- Một lựa chọn duy nhất: *Giữ lịch sử: Không lưu / 1 ngày / 14 ngày / Mãi mãi*. "Không lưu" thì âm thanh cũng không ghi ra đĩa, nên không khôi phục được khi tắt đột ngột; giao diện phải nói rõ.
- Màn hình đầu ghi: "Câu bạn nói được lưu trên máy này 14 ngày để tìm lại. [Đổi]"
- Bản đầu không có: gắn sao, xuất tệp, nghe lại, tìm kiếm nâng cao.

Quy tắc số 6 trong [`AGENTS.md`](../AGENTS.md) đã đổi theo: nội dung nói chỉ được ghi vào kho lịch sử, không vào nhật ký hay số đo.

### Cài đặt: bốn mục

| Mục | Nội dung |
|---|---|
| **Nguồn** | Danh sách, trạng thái, kéo thả thứ tự, thêm |
| **Phím và micro** | Đổi phím, chọn micro, ô nói thử |
| **Chung** | Khởi động cùng máy, ngôn ngữ, vị trí khung nổi, giữ lịch sử |
| **Lịch sử** | Các câu gần đây, sao chép, thử lại |

## 7. Tiêu chí kiểm thử bắt buộc

Người dùng sẽ gỡ ứng dụng nếu gặp một trong ba việc này. Mỗi dòng phải có bài thử trước khi phát hành.

| Không được xảy ra | Bài thử tối thiểu |
|---|---|
| **Nói xong mà mất câu** | Trang lỗi, mất mạng, Chrome tắt, ứng dụng bị giết giữa lượt: luôn thử lại hoặc khôi phục được |
| **Micro mở mà không biết** | Quệt phím, chạm cực nhanh, nhấn nhả sai thứ tự, ứng dụng bị giết: micro phải đóng. Đang thu thì khung nổi phải đang hiện |
| **Dán nhầm cửa sổ** | Đổi cửa sổ giữa lúc xử lý; khung nổi hiện và ẩn không làm đổi focus |

Hai quy tắc cũ vẫn giữ: không bao giờ gửi tin nhắn, và không tự bật cửa sổ chat lên trước mặt người dùng.

## 8. Kiến trúc dự kiến

```
Tauri 2 (Rust + web) ── Unix socket ──▶ daemon.py ── WebSocket ──▶ extension ──▶ trang chat
  khung nổi, cài đặt, khay       ◀── luồng sự kiện ──
```

- Ứng dụng **mới**, không fork Handy, vì mã của họ gắn nhiều với việc tải và chạy mô hình trên máy. Mượn từng phần: khung nổi, chống rung phím, dán chữ, khay hệ thống. Handy theo giấy phép MIT: giữ thông báo bản quyền ở phần mượn, không dùng tên và logo.
- **Giữ `daemon.py` ở giai đoạn đầu** để chốt trải nghiệm. Chuyển sang Rust sau, khi cần phát hành cho người không có Python; `test/run.py` là thước đo khi chuyển.
- Trạng thái phím nằm ở server, không ở giao diện: giao diện treo thì phím và micro vẫn đúng.

**Server phải thêm:**

| Việc | Ghi chú |
|---|---|
| Lệnh theo dõi, giữ kết nối và nhận sự kiện | Trạng thái, thời gian, độ to giọng (`Audio.lv` đã có sẵn mỗi 20 ms), kết quả, lỗi |
| Nhận cạnh phím kèm thời điểm | Thay cho `start`/`stop` ở đường phím tắt |
| Hoàn tác sau khi hủy | Bản thu đã có trong RAM; `retry` hiện dùng được một phần |
| Phân biệt "chưa đăng nhập" với "trang đổi giao diện" | Hiện cả hai đều là không thấy nút đọc chính tả |
| Nhớ theo cặp (profile, trang) | `Daemon.owner` và `Daemon.tabs` đang theo tên trang |
| Tự mở trang khi có lượt nói | Hiện phải gõ `open` |

## 9. Thứ tự làm

| Bước | Nội dung | Xong khi |
|---|---|---|
| **1. Khung nổi và phím** (Linux) | Tauri tối thiểu, luồng sự kiện, phím kiểu mới, dùng server hiện có | Dùng hằng ngày thay F9 cũ; qua tiêu chí "micro" và "dán nhầm" ở mục 7 |
| **2. Lịch sử** | Kho lịch sử, ghi âm khi đang nói, khôi phục | Qua tiêu chí "mất câu" |
| **3. Nguồn và cài đặt** | Bốn trạng thái, chọn profile, màn hình đầu | Người chưa biết dự án tự cài được trên Linux |
| **4. Windows** | Mở khóa âm thanh, cửa sổ ẩn, phím, dán chữ | Ba trang đạt 5/5 lượt |
| **5. Phát hành** | Lõi Rust, bộ cài, tự cập nhật, extension trên Chrome Web Store | |

**Rủi ro lớn nhất, chưa thử:** ngoài Hyprland, Chrome khóa `AudioContext` khi chưa có thao tác thật, và có thể ngừng vẽ cửa sổ ẩn. Hướng thử đầu tiên là bấm qua API trợ năng ([04](04-kinh-nghiem.md), mục "Bấm nút bằng mã"). Nên thử **trước** khi đầu tư nhiều vào bước 3, vì nếu hỏng thì phải đổi cách làm trên Windows và macOS.

**Chuẩn bị máy cho bước 1:** Rust, Bun, WebKitGTK 4.1 đã có. Còn thiếu `gtk-layer-shell`: `omarchy pkg add gtk-layer-shell`.

## 10. Chưa chốt

| bridgeCâu hỏi | Đề xuất |
|---|---|
| Hệ điều hành đầu tiên cho người khác dùng | Windows |
| Trình duyệt đầu tiên | Chrome, rồi Edge và Brave |
| Miễn phí, mã nguồn mở hay bán | Miễn phí và mã nguồn mở |
| Tên ứng dụng | Voice bridge |

## 11. Căn cứ: các sản phẩm khác làm thế nào

Đọc trang trợ giúp và mã nguồn ngày 26/12/2026, chưa dùng thử sản phẩm nào.

| | Nói rảnh tay | Hủy | Lưu trên máy | Giữ bao lâu |
|---|---|---|---|---|
| [Wispr Flow](https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free) | Chạm hai lần trong 0,5 giây | `Esc`, có Hoàn tác | Chữ và âm thanh; mặc định lưu cả lên đám mây | Âm thanh 14 ngày |
| [Willow Voice](https://help.willowvoice.com/en/articles/10876257-hotkey-settings) | Chạm hai lần | Không thấy nói | Chữ và âm thanh | Không thấy nói |
| [Superwhisper](https://superwhisper.com/docs/get-started/history.md) | Chạm một lần | `Esc`, câu trên 30 giây thì hỏi lại | Chữ và âm thanh, ghi ngay khi đang nói | Mãi mãi, chỉnh được |
| [Handy](https://github.com/cjpais/Handy) | Chạm một lần, dưới 0,3 giây | `Esc`, trừ Linux | Chữ và âm thanh | 5 câu gần nhất |

Wispr Flow, Superwhisper và Handy đều có bản Linux và nhắc tới Hyprland trong tài liệu. Không sản phẩm nào công bố độ chính xác tiếng Việt.
