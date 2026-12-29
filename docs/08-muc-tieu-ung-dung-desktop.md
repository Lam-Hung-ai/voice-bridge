# Ứng dụng desktop: mục tiêu và quyết định

Ghi những gì đã thống nhất ngày 26/12/2026, trước khi viết mã; bổ sung ngày 27/12/2026: ba hệ điều hành, chọn trình duyệt, hai ngôn ngữ, Omarchy trước. Mục 1–7 và 10 **đã chốt**. Mục 8–9 là kế hoạch, được đổi khi làm thấy cần.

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

- **Trang nào cũng phải đăng nhập trước** (QD-17). Chưa đăng nhập thì báo ngay lúc nhấn phím, kể cả khi trang cho đọc thử (Gemini, ChatGPT). Ứng dụng không tự xử lý thay người dùng.
- **Mặc định dùng profile sẵn có.** Không phải đăng nhập lại; chọn profile nào là dùng tài khoản đó, kể cả gói trả phí. "Đăng nhập riêng cho ứng dụng này" là lựa chọn phụ.
- **Chọn được trình duyệt** nhân Chromium, không chỉ Chrome (chốt 27/12/2026). Danh sách của bản đầu: [10](10-ke-hoach-sprint.md), mục 8.
- Màn hình đầu hỏi **"Bạn đang dùng Claude ở đâu?"**, không nhắc chữ "profile". Trình duyệt và profile gộp trong một danh sách, ví dụ "Chrome · Cá nhân", "Brave". Máy chỉ có một lựa chọn thì tự chọn.
- Không đọc mật khẩu hay cookie. Không sao chép phiên đăng nhập giữa các profile.
- Trang chat mở bằng `--app`; mở kiểu thường thì người dùng tắt rồi mở lại Chrome bị mất tab cũ ([04](04-kinh-nghiem.md), mục Chrome).
- Trên Windows và macOS, Chrome bắt người dùng tự xác nhận cài extension. Giao diện phải dẫn họ qua bước này.

## 3. Đưa âm thanh vào trang

Đổi ngày 26/12/2026: **một cách cho mọi hệ điều hành**, bơm thẳng trong trang ([02](02-thiet-ke-chi-tiet.md), mục 2). Trước đó Linux định giữ micro ảo; bỏ để chỉ phải viết và thử một lần.

- Ứng dụng luôn tự thu micro và giữ bản thu.
- Trong lúc người dùng nói, trang **mở kèm micro thật** để Chrome không khóa âm thanh, rồi bỏ hết tiếng đó: mã của trang chat không nhận được nó. Chrome hiện biểu tượng micro trong lúc này. Người dùng đã đồng ý đổi quy tắc cũ "trang chat không chạm micro thật".
- F9 đã chuyển sang lõi Rust ngày 26/12/2026 nên dùng cách này. Bản Python dự phòng vẫn mặc định dùng micro ảo.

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
- Bên dưới nhớ nguồn theo **bộ ba (trình duyệt, profile, trang)** ngay từ đầu. Giao diện thêm hai tài khoản cho cùng một trang để sau.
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
- `Esc` trên Hyprland: đã thử, dùng được (27/12/2026). Chỉ giữ phím này trong lúc đang nghe. Nút ✕ có khi nói rảnh tay.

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
- Chữ dán vào cửa sổ đang dùng lúc kết thúc câu. Cửa sổ đã đổi, màn hình đang khóa, hoặc không có ô nào nhận chữ thì để chữ ở clipboard và báo "Chữ đã nằm trong clipboard".

## 6. Lịch sử và cài đặt

### Lịch sử

Đã làm ở sprint 4, trừ nút [Đổi] và chỗ chọn giữ bao lâu, là phần cài đặt của sprint 5. Cách làm: [02](02-thiet-ke-chi-tiet.md), mục 7.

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
| **Chung** | Khởi động cùng máy, ngôn ngữ giao diện (Việt, Anh), vị trí khung nổi, giữ lịch sử |
| **Lịch sử** | Các câu gần đây, sao chép, thử lại |

## 7. Tiêu chí kiểm thử bắt buộc

Người dùng sẽ gỡ ứng dụng nếu gặp một trong ba việc này. Mỗi dòng phải có bài thử trước khi phát hành.

| Không được xảy ra | Bài thử tối thiểu |
|---|---|
| **Nói xong mà mất câu** | Trang lỗi, mất mạng, Chrome tắt, ứng dụng bị giết giữa lượt: luôn thử lại hoặc khôi phục được |
| **Micro mở mà không biết** | Quệt phím, chạm cực nhanh, nhấn nhả sai thứ tự, ứng dụng bị giết, khóa màn hình, máy ngủ: micro phải đóng. Đang thu thì khung nổi phải đang hiện |
| **Dán nhầm cửa sổ** | Đổi cửa sổ giữa lúc xử lý; khung nổi hiện và ẩn không làm đổi focus |

Hai quy tắc cũ vẫn giữ: không bao giờ gửi tin nhắn, và không tự bật cửa sổ chat lên trước mặt người dùng.

## 8. Kiến trúc dự kiến

```
Ứng dụng Tauri 2: giao diện React ◀── sự kiện ── lõi Rust ── WebSocket ──▶ extension ──▶ trang chat
```

- Ứng dụng **mới**, không fork Handy, vì mã của họ gắn nhiều với việc tải và chạy mô hình trên máy. Mượn từng phần: khung nổi, chống rung phím, dán chữ, khay hệ thống. Handy theo giấy phép MIT: giữ thông báo bản quyền ở phần mượn, không dùng tên và logo.
- **Chuyển hết sang Rust trước khi thêm tính năng** (đổi ngày 26/12/2026), để mỗi thứ chỉ viết một lần. `test/run.py` là thước đo khi chuyển; nay bộ thử cũng đã sang Rust (`cargo e2e`). Extension vẫn là JavaScript vì Chrome bắt buộc.
- Trạng thái phím nằm ở lõi Rust, không ở giao diện: giao diện treo thì phím và micro vẫn đúng.

**Lõi Rust còn phải thêm:**

| Việc | Ghi chú | Sprint |
|---|---|---|
| Chạy trong ứng dụng | Phần nhấn, nhả, dán chữ, mở trang phải chuyển từ lệnh `vbctl` vào thư viện | 2 |
| Lệnh theo dõi, giữ kết nối và nhận sự kiện | Trạng thái, thời gian, độ to giọng (`Recording::last_level` đã có sẵn mỗi 20 ms), kết quả, lỗi | 2 |
| Trả mã lỗi thay cho câu tiếng Việt | Để giao diện hiện được hai ngôn ngữ | 2 |
| Nhận cạnh phím kèm thời điểm | Thay cho `start`/`stop` ở đường phím tắt | 3 |
| Hoàn tác sau khi hủy | Bản thu đã có trong RAM; `retry` hiện dùng được một phần | 3 |
| Phân biệt "chưa đăng nhập" với "trang đổi giao diện" | Hiện cả hai đều là không thấy nút đọc chính tả | 5 |
| Nhớ theo bộ ba (trình duyệt, profile, trang) | `State.owner` và `State.tabs` trong `engine/` đang theo tên trang | 5 |
| Tự mở trang khi có lượt nói | Hiện phải gõ `open` | 5 |

## 9. Thứ tự làm

Chín sprint (0 tới 8), tiêu chí kết thúc và việc cần người dùng làm: [10](10-ke-hoach-sprint.md).

## 10. Phát hành

Đã chốt:
- Tên **Voice bridge**, miễn phí, mã nguồn mở (MIT).
- **Công khai ngay khi qua tiêu chí ở mục 7** và xong sprint 6, không qua vòng thử kín. Lần mở đầu tiên phải nói rõ rủi ro tài khoản và việc giọng nói được gửi tới trang chat.
- **Ứng dụng làm cho cả Linux, Windows và macOS** (chốt 27/12/2026). Windows 11 đã dùng thật từ 28/12/2026, chưa có máy Mac, nhưng mã vẫn viết cho cả ba ngay từ đầu; chưa chạy thật thì ghi là chưa thử.
- **Công khai bản Linux trước, chỉ hỗ trợ Omarchy** (chốt 27/12/2026), vì mới chạy thử ở đó. Máy Hyprland khác để sau.
- **Giao diện có tiếng Việt và tiếng Anh** (chốt 27/12/2026).
- Windows, macOS: người dùng tự thử khi có máy, agent không dựng máy ảo (chốt 27/12/2026).

## 11. Căn cứ: các sản phẩm khác làm thế nào

Đọc trang trợ giúp và mã nguồn ngày 26/12/2026, chưa dùng thử sản phẩm nào.

| | Nói rảnh tay | Hủy | Lưu trên máy | Giữ bao lâu |
|---|---|---|---|---|
| [Wispr Flow](https://docs.wisprflow.ai/articles/6391241694-use-flow-hands-free) | Chạm hai lần trong 0,5 giây | `Esc`, có Hoàn tác | Chữ và âm thanh; mặc định lưu cả lên đám mây | Âm thanh 14 ngày |
| [Willow Voice](https://help.willowvoice.com/en/articles/10876257-hotkey-settings) | Chạm hai lần | Không thấy nói | Chữ và âm thanh | Không thấy nói |
| [Superwhisper](https://superwhisper.com/docs/get-started/history.md) | Chạm một lần | `Esc`, câu trên 30 giây thì hỏi lại | Chữ và âm thanh, ghi ngay khi đang nói | Mãi mãi, chỉnh được |
| [Handy](https://github.com/cjpais/Handy) | Chạm một lần, dưới 0,3 giây | `Esc`, trừ Linux | Chữ và âm thanh | 5 câu gần nhất |

Wispr Flow, Superwhisper và Handy đều có bản Linux và nhắc tới Hyprland trong tài liệu. Không sản phẩm nào công bố độ chính xác tiếng Việt.
