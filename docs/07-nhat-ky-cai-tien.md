# Nhật ký cải tiến

Mới nhất ở trên. Mỗi mục ghi: trước ra sao, vì sao, đã đổi gì, đo được gì. Phiên bản là `version` trong `ext/manifest.json`.

## Server, 26/12/2026: giữ tham chiếu cho việc chạy ngầm

- **Trước:** `on_msg` tạo ba việc chạy ngầm (nạp lại tiện ích, nhấn F24 mở khóa âm thanh, nhấn phím trang cần) mà không ai giữ. asyncio chỉ giữ tham chiếu yếu, nên Python có thể dọn mất việc đang chờ. SonarCloud chỉ ra chỗ này.
- **Mức độ:** chưa thấy lần nào xảy ra thật. Khi nhấn phím, luồng phụ của `to_thread` tình cờ giữ hộ. Sửa để phòng, không phải để chữa một lỗi đã gặp.
- **Đã đổi:** `Daemon.spawn` giữ tác vụ tới khi xong. Việc chạy ngầm mới phải dùng nó, không gọi thẳng `asyncio.create_task` rồi bỏ đó.
- **Kiểm chứng:** bài mới trong `loi3` ép dọn bộ nhớ khi ba việc đang chờ: mã cũ mất cả ba, mã mới giữ đủ.

## 0.21.3 — 26/12/2026: thử đưa âm thanh thẳng vào trang (mặc định vẫn là micro ảo)

- **Vì sao:** micro ảo chỉ có trên PipeWire. Muốn chạy trên Windows và macOS mà không cài driver thì phải bơm âm thanh trong trang.
- **Đã đổi:** thêm `PagePlayer` (`daemon.py`) và `play`, `likeMic` (`page.js`), bật bằng `WEBSTT_INPUT=page`. Dùng chung cho cả hai cách: trang tự đóng micro ba lần liền mà không ra chữ thì báo lỗi, không lặp mãi.
- **Đo được**, trang thật, hai cách xen kẽ, mỗi ô 5 lượt, câu mẫu giọng tổng hợp có khoảng im ở cuối; tổng trung vị (thấp–cao), ms:

| Trang | Trong trang | Micro ảo | Đủ câu | Hụt tiếng |
|---|---|---|---|---|
| Claude | 413 (404–421) | 424 (407–435) | 5/5 và 5/5 | 0 và 0 |
| ChatGPT | 1283 (1061–2359) | 1090 (1034–1315) | 5/5 và 5/5 | 0 và 0 |
| Gemini | 853 (818–857) | 838 (805–857) | 5/5 và 5/5 | 0 và 0 |

- ChatGPT chênh ở phần trang xử lý (`trang_xu_ly`), không ở phần webstt (`xa` 52 so với 57). Chưa rõ là ngẫu nhiên hay do cách mới.
- **Chưa biết:** nhả phím ngay khi dứt lời trên trang thật (đệm 60–240 ms sẽ cộng vào), giọng thật, câu dài, Grok, và cách mở khóa âm thanh trên Windows/macOS.

## 26/12/2026: tắt rồi mở lại Chrome không còn mất tab (`webstt.py`, extension vẫn 0.20.2)

- **Trước:** webstt đang chạy, người dùng đóng hết cửa sổ Chrome rồi mở lại thì chỉ thấy New Tab, không có tab cũ.
- **Nguyên nhân:** cửa sổ chat ẩn mở bằng `--new-window` là cửa sổ duyệt web bình thường, nên Chrome coi phiên cũ vẫn còn và không khôi phục.
- **Đã đổi:** `open` mở bằng `--app=URL#webstt`.
- **Đo được:** tái hiện và kiểm trên profile tạm, kết quả ở [04](04-kinh-nghiem.md), mục Chrome. Chưa thử bằng cách đóng Chrome thật của người dùng.
- **Trang thật, kiểu cửa sổ mới**, máy khác, câu mẫu giọng tổng hợp 5–6 giây, không trộn tiếng ồn, mỗi trang 5 lượt, tổng thời gian trung vị (thấp–cao):

| Trang | Đủ câu | ms |
|---|---|---|
| Claude | 5/5 | 411 (401–459) |
| ChatGPT | 5/5 | 1335 (1069–1554) |
| Gemini | 5/5 | 906 (841–1133) |

Không so trực tiếp được với số ở mục dưới vì khác máy và khác câu mẫu. Grok chưa kiểm: profile chưa đăng nhập nên trang không có nút đọc chính tả.

## 0.20.2 — 25/12/2026: nhanh hơn 2,5 lần

### Kết quả

Giọng thật, micro thật, phím F9, trang Claude. Tính từ lúc nhả phím tới lúc có chữ, trung vị (thấp–cao), đơn vị ms.

| Khâu | 0.19 (14 lượt) | 0.20.2 (10 lượt) | Thay đổi |
|---|---|---|---|
| **Tổng** | 1294 (717–1543) | **518** (456–645) | **−60%** |
| Nhận ra người nói đã dứt lời (`xa`) | 488 (84–604) | 108 (54–237) | −78% |
| Claude xử lý (`trang_xu_ly`) | 282 (265–320) | 292 (266–312) | không đổi |
| Chờ chữ cuối (`cho_on_dinh`) | 504 (346–711) | 112 (93–117) | −78% |

10/10 lượt ra chữ, không lỗi. Câu 64 giây không chậm hơn câu 4 giây. Grok, đo bằng câu mẫu: 967 → 600. ChatGPT và Gemini gần như không đổi vì phần lớn thời gian là của trang. Số đầy đủ: [05-so-do-do-tre.md](05-so-do-do-tre.md).

### 1. Nhận biết dứt lời trong nền ồn

- **Trước:** đo đỉnh sóng thô. Nền ồn thì tưởng còn đang nói, lượt nào cũng chờ hết 300 ms.
- **Nguyên nhân:** tiếng ồn của micro gần như toàn bộ là ù trầm dưới 100 Hz, to hơn cả giọng và dao động 20 lần. Nâng ngưỡng không giải quyết được.
- **Đã đổi** (`Audio.level`, `Audio.add` trong `daemon.py`):
  - Lọc bỏ dưới 200 Hz rồi mới đo độ to.
  - Ngưỡng bằng 1,7 lần nền. Tiếng động nhỏ hơn giọng chính 20 lần thì bỏ qua, kể cả người khác nói ở xa.
  - Ngưỡng mới được áp dụng lại cho các khung đã thu.
  - Cả lượt chỉ có tiếng nền thì không còn bị coi là có lời.
- **Đo được:** với câu thật trộn tiếng ồn cùng phổ, thời gian thu thêm sau khi nhả phím giảm từ 340 xuống 60 ms, không cắt lời ở mọi mức giọng đã thử.

### 2. Trả chữ ngay khi máy chủ báo hết chữ

- **Trước:** chờ chữ đứng yên khoảng nửa giây vì không biết còn chữ nào sắp về không.
- **Phát hiện:** Claude luôn gửi một tin kết thúc sau chữ cuối. Grok cũng có tin tương tự.
- **Đã đổi** (`shape`, `harvest`, `doJob` trong `ext/page.js`): trang **tự học** loại tin chỉ đến đúng một lần và sau cùng. Ba lượt liền giống nhau mới dùng, sai một lần là học lại. Không có dòng nào viết riêng cho từng trang.
- **An toàn hơn trước:** đã biết trang có tin kết thúc mà tin chưa tới thì chờ thêm, nên mạng chậm không làm cụt câu.
- **Riêng tư:** chỉ xem tên trường và loại tin, không lưu nội dung.

### 3. Bỏ dấu chấm cuối lượt nói

- Trang nào cũng tự thêm dấu chấm ở cuối. Giờ webstt bỏ dấu **cuối cùng** trước khi chèn chữ (`no_dot` trong `daemon.py`).
- Giữ nguyên `?`, `!`, `...`, chữ viết tắt như `v.v.` và mọi dấu chấm ở giữa.
- Đã thử 20 lượt trên bốn trang thật: không lượt nào còn dấu chấm cuối, dấu hỏi và dấu chấm giữa câu còn nguyên.

### 4. Sửa lỗi: F9 cắt ngang lượt đọc từ file

Nhả F9 khi một lệnh `file` đang chạy từng làm lượt đó dừng sớm, và chữ của file bị dán vào cửa sổ đang dùng. Giờ `stop` chỉ dừng lượt thu từ micro.

### 5. Công cụ đo và kiểm thử

- `trace` ghi thêm sự kiện mạng (chỉ hình dạng tin).
- Số đo có thêm `thu_them`, `chot`, `nen_giong`.
- Nhóm kiểm thử mới `ket`: học tin kết thúc, mạng chậm, trang thôi gửi tin, chữ đến sau cả tin kết thúc. `loi1` có thêm bài cho mục 3 và 4.

### Còn tồn đọng

- Lượt đầu sau khi micro ngủ mất khoảng 0,48 giây mới thu được tiếng. Nói cùng lúc nhấn phím cũng có thể mất từ đầu (nghi ngờ, chưa chứng minh). Cách xử lý là giữ micro luôn sẵn sàng; người dùng chưa quyết.
- `sparse()` (nghi thiếu chữ) kém nhạy hơn trước khi giọng nhỏ, vì cách đo mới tính ít khung có tiếng hơn. Chỉ đáng kể với Gemini.
- Gemini vẫn hay cụt câu cuối (3/5 đủ), nên chỉ để dự phòng.

## 0.19 — 25/12/2026: bản đầu tiên trên GitHub

Chạy được từ đầu tới cuối: giữ F9, nói, nhả, chữ hiện ở con trỏ, qua bốn trang Claude, Grok, ChatGPT, Gemini. Những lỗi đã sửa trước bản này nằm ở [04-kinh-nghiem.md](04-kinh-nghiem.md).
