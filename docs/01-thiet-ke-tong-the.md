# Thiết kế tổng thể (high level)

Đọc tài liệu này trước. Nó trả lời: webstt làm gì, gồm những phần nào, vì sao thiết kế như vậy. Chi tiết từng hàm, từng hằng số nằm ở [02-thiet-ke-chi-tiet.md](02-thiet-ke-chi-tiet.md).

## 1. Bài toán

Giữ một phím ở **bất kỳ ứng dụng nào**, nói, nhả phím, chữ hiện tại con trỏ (giống Wispr Flow). Nguồn nhận dạng là nút đọc chính tả của các **web chat đã đăng nhập**: Claude, Grok, ChatGPT, Gemini.

**Ràng buộc**
- Không dùng API chính thức, không phát sinh chi phí API.
- Một mã chung cho mọi trang. Thêm trang không phải viết adapter riêng.
- Ưu tiên theo thứ tự: không mất lời nói, không gây hại (gửi nhầm tin, bỏ quên micro mở), rồi mới tới độ trễ.

**Ngoài phạm vi hiện tại:** làm sạch văn bản, từ điển cá nhân, nhận dạng trên máy, hệ điều hành khác Linux.

## 2. Ý tưởng cốt lõi

> Trang web tự lo mã hóa, gửi, xác thực và giao thức. Ta chỉ thay **đầu vào** (micro) và đọc **đầu ra** (ô nhập).

- **Đầu vào thay ở tầng thiết bị**: một micro ảo PipeWire. Trang nào cũng phải xin trình duyệt một micro, nên làm một lần là phủ mọi kiểu trang (MediaRecorder, WebAudio, WebRTC, Web Speech).
- **Đầu ra đọc ở ô nhập**: trang nào có dictation cũng đưa chữ vào đó.
- Không cần biết endpoint, token hay cookie của trang nào.

## 3. Các thành phần

```
┌ Desktop (Hyprland) ──────────────────────────────────────────────────────┐
│  F9 nhấn / nhả ──▶ webstt.py press / release ──┐      ▲ dán vào con trỏ  │
└────────────────────────────────────────────────┼──────┼──────────────────┘
                                    Unix socket  ▼      │ chữ
┌ daemon.py (server) ──────────────────────────────────────────────────────┐
│  capture ──▶ Audio (giữ cả lượt trong RAM) ──▶ Player ──▶ micro ảo       │
│  drive / attempt: chọn trang, điều khiển một lượt, thử lại, chuyển trang │
└──────▲───────────────────────────────────────────────────────┬───────────┘
       │ pw-record                          WebSocket 127.0.0.1:8766
   micro thật                                                  ▼
┌ Chrome đã đăng nhập ─────────────────────────────────────────────────────┐
│  background.js  định tuyến theo tên miền, lưu công thức                  │
│  bridge.js      cầu nối, chỉ chạy trên tab có #webstt                    │
│  page.js        trong trang: bấm nút, ép dùng micro ảo, đọc và dọn ô nhập│
│  [Claude] [Grok] [ChatGPT]  workspace ẩn    [Gemini]  màn hình ảo WEBSTT │
└──────────────────────────────────────────────────────────────────────────┘
```

| Phần | Trách nhiệm | Không được biết |
|---|---|---|
| `webstt.py` | Lệnh gọi, cửa sổ, chèn chữ, thông báo | Âm thanh, giao diện trang |
| `daemon.py` | Âm thanh, vòng đời lượt nói, chọn trang, thử lại | DOM của trang |
| `ext/page.js` | Trang: nút, micro, ô nhập | Âm thanh đến từ đâu, ai nhận chữ |
| `ext/background.js`, `bridge.js` | Chuyển tin | Nội dung tin |
| Công thức (JSON theo tên miền) | Khác biệt của từng trang, **tự học** | |

Giữ ranh giới này: đổi hệ điều hành thì chỉ thay phần âm thanh và cửa sổ, thêm trang thì không đụng phần âm thanh.

## 4. Một lượt nói

```
Người dùng      webstt.py      daemon                      page.js (trong trang)
nhấn F9 ──────▶ press ───────▶ thu micro thật NGAY
                               begin ─────────────────────▶ dọn ô nhập, bấm nút mic
đang nói ─────────────────────▶ giữ trong bộ đệm            trang gọi getUserMedia → nhận micro ảo
                               ◀──────────── mic open ───── chờ tới khi trang THẬT SỰ nghe
                               xả bộ đệm vào micro ảo ────▶ trang nhận dạng
nhả F9 ───────▶ release ─────▶ thu nốt tới khi dứt lời
                               phát hết + im lặng đệm
                               tick want=end ─────────────▶ bấm nút dừng
                               ◀────────────── result ───── chờ chữ đứng yên, trả chữ
chữ hiện ◀──── dán ◀────────── trả lời lệnh stop
                               ◀──── late / recipe / clean  theo dõi thêm 0,9 giây, học, dọn ô nhập
```

Ba việc **độc lập nhau**, nên không việc nào chặn việc nào:
1. **Thu** bắt đầu ngay khi nhấn phím, không đợi trang.
2. **Phát** vào micro ảo chỉ chạy khi trang đang nghe, và tua lại được.
3. **Điều khiển trang** có thể hỏng và làm lại nhiều lần trên cùng một bản thu.

Nhờ đó: nói ngay lúc nhấn phím không mất chữ đầu; trang lỗi thì phát lại sang trang khác, không phải nói lại; nói lượt hai khi lượt một chưa xong vẫn được.

## 5. Các quyết định chính

| # | Quyết định | Phương án bị loại | Lý do |
|---|---|---|---|
| 1 | Điều khiển giao diện qua **extension** trong Chrome thường | CDP, Playwright headless, gọi endpoint nội bộ | Không chép token, không giả dấu vân tay trình duyệt; một mã cho mọi trang |
| 2 | **Micro ảo PipeWire** | Bơm track giả bằng `MediaStreamTrackGenerator`; để trang dùng micro thật | Track thật của Chrome, không API phi chuẩn, có bộ đệm, phát lại được. Ngoài Linux thì phải bơm trong trang, đang thử ([08](08-muc-tieu-ung-dung-desktop.md)) |
| 3 | `page.js` ép `getUserMedia` của tab sang micro ảo | Đổi micro mặc định của hệ thống, `PULSE_SOURCE` | Không ảnh hưởng ứng dụng khác; dùng được Chrome hằng ngày |
| 4 | **Tự dò nút** theo nhãn, rồi lưu công thức | Selector viết tay từng trang; bắt người dùng dạy trước | Cả bốn trang tự dò được, không cần dạy. `learn` còn để dự phòng |
| 5 | Lệnh theo **trạng thái mong muốn**, gửi lại mỗi 25 ms | Lệnh một lần (`stop`, `cancel`) | Mất hay đảo thứ tự tin không để lại micro mở. Mất nhịp 5 giây thì trang tự đóng |
| 6 | **Trả chữ trước, dọn sau**, theo dõi thêm để học thời gian chờ | Chờ cố định | Dọn dẹp không tính vào độ trễ; tự chỉnh theo từng trang |
| 7 | Cửa sổ ẩn, tự cấp nhịp khung hình | Luôn hiện cửa sổ | Không làm phiền. Riêng Gemini cần màn hình ảo. Mở kiểu ứng dụng (`--app`) để người dùng tắt và mở lại Chrome vẫn được khôi phục tab |
| 8 | Dán qua clipboard rồi trả lại clipboard cũ | Gõ từng phím bằng `wtype` | Không xung đột bộ gõ tiếng Việt fcitx5 |
| 9 | Server chạy trước mắt trong tmux | Dịch vụ nền | Yêu cầu của người dùng: `Ctrl+C` là tắt hẳn |

Bằng chứng cho từng quyết định: [04-kinh-nghiem.md](04-kinh-nghiem.md).

## 6. An toàn

**Không gây hại trên trang**
- Không bao giờ bấm nút gửi. Bốn lớp: loại theo nhãn; "Submit" trơn chỉ được coi là nút dừng khi ô nhập trống; hai ứng viên ngang nhau thì không bấm; chặn sự kiện `submit` trong lúc có lượt.
- Chỉ hoạt động trên tab mở bằng `#webstt`. Tab chat bình thường không bị đụng.
- Chữ lạ có sẵn trong ô nhập được sao lưu trước khi dọn.

**Micro**
- Tab của webstt không bao giờ chạm micro thật.
- Server tắt kiểu gì thì tiến trình thu cũng tắt theo (`setpriv --pdeathsig`).

**Ranh giới tin cậy**
- WebSocket chỉ nghe ở `127.0.0.1` và chỉ nhận đúng ID extension, vì trang web bất kỳ cũng có thể thử nối vào.
- Unix socket quyền `0600`.
- Extension không xin quyền cookie; quyền trang chỉ gồm bốn tên miền.
- Tệp số đo không chứa nội dung nói. Riêng màn hình server có in chữ nhận được.

## 7. Độ trễ (tóm tắt)

Tính từ lúc nhả phím tới lúc có chữ, qua Claude: khoảng **0,45 giây** nếu đã dứt lời, **0,7 giây** nếu nhả ngay (câu mẫu); giọng thật trung vị **0,52 giây** (10 lượt), bản trước 1,29 giây. Riêng Claude chiếm 0,29 giây. Chi tiết và hướng rút ngắn: [05-so-do-do-tre.md](05-so-do-do-tre.md).

## 8. Rủi ro và giới hạn

- **Điều khoản sử dụng**: tự động hóa giao diện có thể trái điều khoản của nhà cung cấp và ảnh hưởng tài khoản. Xem [06-khao-sat.md](06-khao-sat.md).
- **Trang đổi giao diện** là chuyện chắc chắn xảy ra. Hệ thống sẽ báo lỗi kèm danh sách nút thay vì bấm bừa. Cách xử lý: [03-van-hanh-go-loi.md](03-van-hanh-go-loi.md).
- **Âm thanh được gửi tới bên thứ ba.** Không dùng cho nội dung mật.
- Chỉ chạy trên Linux có PipeWire. Phần cửa sổ và phím thật gắn với Hyprland 0.57 (cấu hình Lua).
- Trang trong iframe khác nguồn hoặc closed shadow DOM chưa hỗ trợ.
- Chưa có nguồn nhận dạng trên máy để dự phòng khi mọi trang cùng hỏng.

## 9. Hướng phát triển

1. **Giảm độ trễ**: xem mục 6 của [05-so-do-do-tre.md](05-so-do-do-tre.md).
2. **Nguồn nhận dạng trên máy** làm dự phòng, dùng chung giao diện với một trang: nhận `Audio`, trả chữ.
3. **Làm sạch văn bản**, chia ba mức theo chi phí: quy tắc trên máy (từ đệm, từ điển tên riêng, "xuống dòng") → mô hình nhỏ trên máy → nhờ chính web chat viết lại, gắn vào phím riêng. Bỏ từ đệm tiếng Việt phải thận trọng, vì "à", "ừ" nhiều khi mang nghĩa.
4. **Văn phong theo ứng dụng**: đã biết cửa sổ đích lúc nhả phím.
5. Tự khởi động cùng máy (chưa làm; hiện người dùng chọn chạy trước mắt).
