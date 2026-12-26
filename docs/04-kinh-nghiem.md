# Kinh nghiệm

Những điều đã trả giá mới biết. Mỗi mục đều có bằng chứng từ máy thật hoặc phép thử; mục nào là suy đoán có ghi rõ. Môi trường: Chrome 159, Hyprland 0.57.2, PipeWire 1.6.12, ngày 25/12/2026.

## 1. Mười bài học quan trọng nhất

1. **Trang mô phỏng đạt 100% vẫn hỏng trên trang thật.** Năm lỗi nặng nhất chỉ lộ ra ở trang thật (mục 2). Chỉ kết luận sau khi chạy lặp trên trang thật.
2. **Cửa sổ ẩn không có khung hình.** Ở workspace ẩn, `requestAnimationFrame` chạy 0 lần/giây dù `visibilityState` vẫn là `visible`. Trang hỏng theo kiểu rất khó đoán.
3. **Micro mở chưa có nghĩa là trang đang nghe.** Nhiều trang còn nối máy chủ và bỏ phần tiếng trước đó. Phải đợi dấu hiệu đã gửi âm thanh.
4. **Ra lệnh bằng trạng thái mong muốn, lặp lại liên tục**, đừng gửi lệnh một lần. Lệnh một lần bị mất hay tới sai thứ tự là micro bị bỏ mở.
5. **Điều học được phải kiểm chứng được và tự bỏ được.** Một cờ học nhầm (`trusted`) từng làm Claude chậm từ 1 lên 10 giây ở mọi lượt sau.
6. **Giữ bản thu của cả lượt.** Trang lỗi là chuyện thường; bắt người dùng nói lại mới là thất bại.
7. **Thà không bấm còn hơn bấm nhầm.** Nút gửi của trang có thể tên là "Submit".
8. **Tối ưu quá tay làm mất ổn định.** Giảm đệm từ 100 xuống 40 ms bớt được 40 ms nhưng gây ngắt đôi từ.
9. **Nghi ngờ phép đo trước.** Vài con số và vài lần "đạt" đầu tiên là sai do cách đo (mục 5).
10. **Tiến trình con phải chết theo cha.** Dùng `setpriv --pdeathsig KILL`, đừng trông vào khối `finally`.

## 2. Lỗi chỉ trang thật mới lộ ra

| Triệu chứng | Nguyên nhân | Cách xử lý |
|---|---|---|
| Claude trả trống | Không có khung hình nên Claude kẹt ở một `textarea` tạm phủ lên ô thật đang bị `inert`. Chữ vào ô thật, webstt đọc ô tạm | Tự cấp nhịp khung hình; coi các ô chồng nhau là một |
| Grok chờ thừa 4 giây | `id` của nút sinh mới sau mỗi lượt, tưởng trang chưa xong | Không so `id` khi xét trạng thái nghỉ |
| Gemini không phản ứng, cả với cú bấm thật | Bản đã đăng nhập cần cửa sổ được vẽ. Tự cấp `requestAnimationFrame`, giả `IntersectionObserver`/`ResizeObserver`, kết thúc hoạt ảnh đều không đủ | Màn hình ảo headless 15 Hz |
| Gemini trả cụt | Xem mục 3 | Thêm im lặng cuối, tự phát hiện, chuyển trang |
| Claude chậm 10 giây | Học nhầm là cần phím thật, mà phím không tới cửa sổ | Chỉ tin khi thấy sự kiện `isTrusted` tới nút |
| Mọi lượt hỏng sau khi khởi động lại máy | Extension có ở hai profile, server chỉ nhớ kết nối sau cùng | Mỗi kết nối một danh sách tab |
| Ô nháp của người dùng có thể bị xóa | `claude.ai/new` dùng chung nháp giữa các tab | Sao lưu chữ lạ trước khi dọn |

## 3. Vì sao Gemini trả cụt

Theo dõi từng gói tin: ở cả 5 lượt, trang gửi đi **cùng lượng âm thanh, tới giây cuối**. Lượt cụt là lượt máy chủ trả lời sớm (215–260 ms sau khi dừng), lượt đủ trả lời muộn hơn (320–420 ms). Chữ bị cụt luôn dừng ở **cuối một câu**: máy chủ chỉ trả các câu đã chốt và bỏ câu đang dở.

| Im lặng thêm sau âm cuối | Đủ câu |
|---|---|
| 0 | 5/10 |
| 0,6 giây, thử lần đầu với một đoạn | 5/5 |
| 1,2 giây, cùng đoạn đó | 5/5 |
| 0,6–1,2 giây, nhiều đoạn khác nhau | Vẫn cụt ở vài đoạn |

Tức là đỡ nhiều nhưng **không dứt điểm**, nên Gemini chỉ làm dự phòng. Cụt thì phát lại trên chính Gemini thường cụt y như cũ.

## 4. Kiến thức nền đã đo

### Bấm nút bằng mã
| Cách | Nút nghe `click` | Nút nghe `pointerdown` | `isTrusted` | Mở khóa `AudioContext` |
|---|---|---|---|---|
| `el.click()` | Được | **Không** | Không | Không |
| Chuỗi sự kiện đầy đủ | Được | Được | Không | Không |
| Phím thật từ Hyprland vào nút đang focus | Được | Không | **Có** | **Có** |

- `AudioContext` bị khóa tới khi có thao tác thật, **trừ khi trang đang thu micro thật của Chrome** (micro ảo PipeWire cũng tính). Đo lại 26/12/2026 trên Chromium, không cờ autoplay, không thao tác: micro ảo chạy được ngay, track tự tạo thì bị khóa. Mã Chromium (`AutoplayPolicy::IsDocumentAllowedToPlay`) cũng ghi vậy. Bản trước của tài liệu này ghi "vẫn bị khóa kể cả khi micro đã mở"; chưa rõ lần đó đo trong điều kiện nào.
- **Cách mở khóa đang dùng:** mở kèm một micro thật. Trên cửa sổ mới tinh của Claude, ChatGPT, Gemini, `hasBeenActive` là `false` từ đầu tới cuối mà vẫn đạt 15/15 lượt (Chrome 159, Linux). Windows và macOS chưa thử.
- Trang tự tải lại thì Chrome **giữ** trạng thái đã có thao tác. Muốn thử phần khóa phải mở cửa sổ mới, tải lại là chưa đủ.
- Cú bấm qua API trợ năng được Chromium tính là thao tác thật (`AXObject::OnNativeClickAction`). Mới đọc mã, **chưa thử**. Cửa sổ `--app` không được miễn khóa, chỉ ứng dụng web đã cài mới được.
- Chrome không tính `Shift` là thao tác của người dùng. `F24` thì có, và vô hại.
- Cửa sổ không có focus thì `el.focus()` đổi `activeElement` nhưng **không phát sự kiện** `focus`; phải phát bù.
- `hyprctl dispatch hl.dsp.send_shortcut` gửi được phím tới cửa sổ **ẩn** mà không đổi focus.

### Xóa ô nhập
| Cách | ProseMirror | Lexical | Quill | Textarea React |
|---|---|---|---|---|
| Gán `innerHTML` / `value` | Đạt | Không | Đạt | **Hỏng ngầm** |
| `execCommand('delete')` | Đạt | Không | Đạt | Đạt |
| `beforeinput` | Không | Đạt | Không | Không |
| **Thang cả hai, có kiểm tra** | Đạt | Đạt | Đạt | Đạt |

"Hỏng ngầm": màn hình trống nhưng dữ liệu bên trong còn nguyên, câu cũ hiện lại ở lượt sau.

### Micro ảo và PipeWire
- Nguồn `Audio/Source/Virtual` hiện thẳng trong Chrome, không cần bọc bằng `module-remap-source`. Chrome chỉ ẩn nguồn loại `monitor`.
- Phát vào micro ảo **phải nối dây tường minh** (`pw-link`). Quên nối thì thu được im lặng mà không báo lỗi.
- Nhiều trang cùng nghe một micro ảo được.
- Mọi cổng micro báo "not available" thì micro ảo tự thành mặc định, dù độ ưu tiên thấp. Cắm micro thật vào là hết.
- Luồng chưa nối dây không được chạy, nên lệnh ghi vào `pw-cat` bị kẹt vô hạn.
- Khử vọng và lọc ồn của Chrome được tắt vì cần thời gian thích nghi, có thể làm méo những từ đầu. *(Lý do này là suy luận, chưa đo riêng.)*

### Tiếng ồn của micro thật
Đo micro gắn trong của máy, lúc không ai nói (biên độ theo dải tần, trung vị mỗi khung 20 ms):

| Dải | < 100 Hz | 100–200 | 200–6400 Hz, mỗi dải | Độ dao động p95/p5 |
|---|---|---|---|---|
| Biên độ | **408.000** | 26.000 | 8.500–12.700 | < 100 Hz: 20 lần; 200–6400 Hz: 1,3–3 lần |

- Gần như toàn bộ là **ù trầm**, tai người ít nghe thấy. Đo đỉnh sóng thô thì tưởng nền rất ồn; bỏ dưới 200 Hz thì nền rất phẳng, dễ tách khỏi giọng.
- Nâng ngưỡng không giải quyết được: tiếng ù dao động 20 lần, ngưỡng nào cũng lọt hoặc cắt mất lời.
- Chấm bằng câu thật trộn tiếng ồn cùng phổ: thời gian nhận ra dứt lời giảm từ 340 xuống 60 ms, 0 ms lời bị cắt ở mọi mức giọng đã thử (mốc dứt lời: nhỏ hơn 12% mức giọng to).

### Máy chủ của trang báo hết chữ
Theo dõi 7 lượt Claude: sau khi bấm dừng 220–300 ms, chữ cuối về dồn dập rồi tới `TranscriptEndpoint` và `TranscriptStreamEnd`. Nút của Claude về nghỉ **ngay** khi bấm dừng, nên trạng thái nút không cho biết chữ đã về đủ chưa. WebSocket cũng **không đóng** trong ít nhất một giây sau đó, nên không dùng việc đóng kết nối làm dấu hiệu được.

### Bơm âm thanh ngay trong trang (làm lại 26/12/2026, thử nghiệm)
Đã chạy được trên Claude, ChatGPT, Gemini bằng `AudioContext` + `MediaStreamAudioDestinationNode`, xem [02](02-thiet-ke-chi-tiet.md), mục 2. Điều học được:
- **Track giả phải cư xử như micro.** Gemini gọi `applyConstraints` ngay sau khi mở; track tự tạo từ chối và Gemini báo "Unable to access the microphone".
- **Đệm cố định 60 ms không đủ.** Khung đi qua luồng chính của trang; trên ChatGPT có 3/5 lượt bị hụt tiếng. Đệm tự chỉnh thì hết.
- **Trang tự đóng micro mà không ra chữ từng làm webstt lặp mãi** và chặn mọi lượt sau. Giờ dừng sau ba lần.

Ghi chép của lần thử đầu, đã bỏ:
Track tạo từ `AudioContext` bị kẹt `suspended`. `MediaStreamTrackGenerator` chạy được với MediaRecorder và WebRTC, nhưng là API phi chuẩn của Chromium.

### Chrome
- Chrome bản chính thức không nhận `--load-extension`; Chromium thì có. Vì vậy kiểm thử dùng Chromium, trang thật phải nạp tay.
- Tắt Developer mode thì extension nạp tay bị vô hiệu ở lần nạp lại kế tiếp.
- Đọc `chrome.storage` lúc nhận lệnh làm lệnh sau vượt lệnh trước. Nạp sẵn vào bộ nhớ.
- Headless Chromium chỉ nhận **một** URL trên dòng lệnh.
- **Cửa sổ ẩn kiểu thường làm người dùng mất tab cũ.** Mọi profile trong một thư mục dữ liệu chung một tiến trình. Người dùng đóng hết cửa sổ của mình rồi mở lại, Chrome thấy còn cửa sổ duyệt web của webstt nên không khôi phục phiên. Cửa sổ `--app` không bị tính. Đo trên Chrome 159, profile tạm, Xvfb, bật "tiếp tục từ nơi đã dừng", mỗi ca một lần:

  | Cửa sổ của webstt | Đóng rồi mở lại Chrome | webstt mở lúc Chrome đang tắt |
  |---|---|---|
  | Không có | Đủ tab cũ | |
  | `--new-window` | Chỉ có New Tab, mất tab cũ | Kéo theo tab cũ của người dùng; sau đó họ mở Chrome chỉ thấy New Tab |
  | `--app` | Đủ tab cũ | Chỉ hiện trang chat; sau đó họ mở Chrome vẫn đủ tab cũ |

- Tab nền: `requestAnimationFrame` 0 lần, hẹn giờ 20 ms chỉ chạy 5/150 lần trong 3 giây. Cờ chống làm chậm cứu được hẹn giờ, **không cứu được khung hình**. Vì vậy mỗi trang một cửa sổ riêng, và nhịp chờ lấy từ server.

### Lõi Rust (26/12/2026)
- **Tắt gom gói tin (`TCP_NODELAY`) cho WebSocket nội bộ.** asyncio tự tắt, Tokio thì không. Không tắt thì tin nhỏ trễ thêm khoảng 30 ms, lúc có lúc không, trông như do máy nặng tải.
- **`handy-recorder` chậm trên Linux:** khoảng 340 ms mới có khung đầu, `pw-record` 55–63 ms, đo trên cùng máy. Trong PipeWire thử nghiệm nó còn không đóng được micro sau 5 giây. Vì vậy Linux dùng `pw-record`. Trên Windows và macOS chưa đo.
- **Từ bị lặp ("tam tam") nghĩa là tiếng bị đứt giữa từ**, không phải máy nhận dạng sai. Nguyên nhân đã gặp: micro giao tiếng từng cục, và đệm đầu tiên quá mỏng khi trang vừa mở.
- **"Không to" chưa chắc là im lặng.** Nói liền một mạch từ đầu thì mức nền bị đo theo chính giọng nói. Muốn bỏ khung để đuổi kịp phải dùng `surely_quiet`, không dùng `!loud`.

### Đọc chữ
- Với bộ soạn thảo không phải textarea, `innerText` của hai đoạn liền nhau ra **hai** dấu xuống dòng. Phải ghép từng đoạn con.
- Đổi `value` của textarea không tạo thay đổi DOM, `MutationObserver` không thấy; phải đọc lại theo nhịp.
- Chuẩn hóa NFC và bỏ ký tự độ rộng 0, nếu không so sánh chữ tiếng Việt sẽ sai.
- Đừng bấm theo tọa độ (cửa sổ đổi cỡ là trúng nút khác) và đừng đọc bằng Ctrl+A (mất focus là chọn cả trang).
- Extension khác như Grammarly chèn nút và ô nhập vào trang. Phải lọc theo nhãn, đừng đếm vị trí.

### Hyprland
- Nạp lại cấu hình sẽ xếp lại màn hình ảo sát màn hình thật, trừ khi có quy tắc `hl.monitor`.
- `wtype` không kích hoạt phím tắt Hyprland, phím đi thẳng vào ứng dụng. Muốn thử phím tắt thì gọi trực tiếp lệnh của nó.
- Dán trên Omarchy: `hyprctl dispatch 'o.universal_paste'` tự chọn đúng phím cho terminal.
- Muốn thử chèn chữ mà không đụng người dùng: chạy một Hyprland lồng nhau trong workspace ẩn. Đặt `XDG_RUNTIME_DIR` riêng và `HYPRLAND_NO_SD_VARS=1`, `HYPRLAND_NO_SD_TARGET=1`, `HYPRLAND_NO_SD_NOTIFY=1` để nó không đụng phiên thật. `sway` không màn hình không chứa được Hyprland 0.57 vì thiếu `xdg_wm_base` bản 6.

## 5. Bẫy khi đo và kiểm thử

| Bẫy | Hậu quả |
|---|---|
| Tính giờ từ lúc nạp xong file thay vì lúc nói xong | Độ trễ báo dư khoảng 1,8 giây |
| Trang mô phỏng tắt sẵn khóa autoplay | Che mất lỗi `AudioContext` bị khóa |
| Gọi `reload` nhầm một extension có sẵn của Chromium | Bài thử "đạt" mà không thử gì |
| Profile thử không bật Developer mode | Tưởng cơ chế tự nạp lại bị hỏng |
| Hai bộ thử dùng chung cổng | Lỗi ngẫu nhiên, trông như lỗi sản phẩm |
| Môi trường khởi động dở không được dọn | Lần chạy sau hỏng dây chuyền |
| `pkill -f` theo mẫu rộng | Giết nhầm server khác, hoặc chính lệnh đang chạy |
| Người dùng bấm F9 đúng lúc agent đang chạy `file` | Lượt thử bị cắt ngang. Đã chặn: `stop` chỉ dừng lượt thu từ micro |
| Chạy server từ phiên của agent | Phiên bị ngắt thì server tắt theo |

Cách làm tốt: "nhận dạng" bằng nốt nhạc. Biết chính xác từ nào mất, mất bao nhiêu ms đầu và cuối, không phụ thuộc chất lượng nhận dạng.

## 6. Giả thuyết đã bị bác bỏ

Ghi lại để không ai đi lại đường cũ.

| Từng nghĩ | Thực tế |
|---|---|
| Gemini cụt vì đọc chữ quá sớm | Chờ thêm 4,5 giây chữ không về thêm |
| Gemini cụt vì trang tự đóng micro khi nghỉ | Micro vẫn mở suốt lượt |
| Phải dạy công thức cho từng trang | Bốn trang đều tự dò được |
| Cửa sổ ẩn là đủ cho mọi trang | Gemini cần được vẽ thật |
| Bù `IntersectionObserver`, `ResizeObserver`, kết thúc hoạt ảnh sẽ cứu Gemini | Không đủ, đã gỡ bỏ cho gọn mã |
| Kết nối nhận dạng đóng lại là dấu hiệu hết chữ | Claude giữ kết nối mở; phải dựa vào tin kết thúc |
| Micro ồn thì phải nâng ngưỡng | Ồn là ù trầm; lọc bỏ âm trầm mới đúng |
| PipeWire bị treo khi không lượt nào chạy | PipeWire khỏe; lệnh bị gửi nhầm profile Chrome |
| Điều khiển qua DevTools cho chắc | Tác giả MicPipe báo từng bị bắt xác minh; quyền `debugger` cũng quá rộng |

## 7. Quy tắc bất biến khi sửa mã

- Không bấm nút nào chưa qua `danger()`, `stopBtn()` hoặc `autoStart()`.
- Không gán thẳng `value` / `innerHTML`.
- Mọi bước chờ trong một lượt phải qua `during()`, để hủy và mất kết nối luôn có tác dụng.
- Mọi lối thoát của một lượt đều phải đóng micro và gửi `clean`.
- Trang chat không bao giờ được nhận tiếng từ micro thật. Ở chế độ bơm trong trang, `page.js` có mở micro thật để Chrome không khóa âm thanh, nhưng giữ track đó cho riêng mình và đóng khi hết lượt.
- Không `if` theo tên miền trong `page.js`.
- Không ghi nội dung nói vào tệp số đo.
