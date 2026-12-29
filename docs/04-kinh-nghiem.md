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
| Claude trả trống | Không có khung hình nên Claude kẹt ở một `textarea` tạm phủ lên ô thật đang bị `inert`. Chữ vào ô thật, Voice bridge đọc ô tạm | Tự cấp nhịp khung hình; coi các ô chồng nhau là một |
| Grok chờ thừa 4 giây | `id` của nút sinh mới sau mỗi lượt, tưởng trang chưa xong | Không so `id` khi xét trạng thái nghỉ |
| Gemini không phản ứng, cả với cú bấm thật | Bản đã đăng nhập cần cửa sổ được vẽ. Tự cấp `requestAnimationFrame`, giả `IntersectionObserver`/`ResizeObserver`, kết thúc hoạt ảnh đều không đủ | Màn hình ảo headless 15 Hz |
| Gemini trả cụt | Xem mục 3 | Thêm im lặng cuối, tự phát hiện, chuyển trang |
| Claude chậm 10 giây | Học nhầm là cần phím thật, mà phím không tới cửa sổ | Chỉ tin khi thấy sự kiện `isTrusted` tới nút |
| Mọi lượt hỏng sau khi khởi động lại máy | Extension có ở hai profile, server chỉ nhớ kết nối sau cùng | Mỗi kết nối một danh sách tab |
| ChatGPT chưa đăng nhập: lượt đầu được, các lượt sau `không mở micro` hoặc `không trả chữ` | Hết lượt đọc dùng thử, trang bật `<dialog>` đăng nhập. Ô nhập và nút vẫn nằm sau nó, nên tưởng trang còn dùng được | Lượt hỏng thì xét hộp chặn cả trang trước khi kết luận là lỗi micro |
| Gemini, ChatGPT chưa đăng nhập vẫn hiện "dùng được" | Có đủ ô nhập và nút mic; dấu hiệu duy nhất là nút "Sign in", "Log in", và nút đó có thể hiện sau nút mic | Khớp cả nhãn nút, xem lại sau 2 và 6 giây |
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
- **Cách mở khóa đang dùng:** mở kèm một micro thật. Trên cửa sổ mới tinh của Claude, ChatGPT, Gemini, `hasBeenActive` là `false` từ đầu tới cuối mà vẫn đạt 15/15 lượt (Chrome 159, Linux). Windows 11 dùng thật ổn (29/12/2026), chưa đếm theo lượt; macOS chưa thử.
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

### Bộ đệm giữa track và WebAudio
Đầy đủ, kèm cách đo lại: [11](11-dut-tu-va-bo-dem-chromium.md). Trang nghe bằng `createMediaStreamSource` (trong bốn trang chỉ Grok có thể) thì Chromium đặt một bộ đệm ở giữa track và trang (`webaudio_media_stream_audio_sink.cc`, Chromium 159). Bốn tính chất của nó, đọc từ mã nguồn và khớp với trace:

| Tính chất | Hậu quả |
|---|---|
| Lúc đầu **trống**, không tự nạp trước | Khối kế tới muộn 0,01 ms cũng là hụt |
| Hụt thì chèn **cả một khối câm**, không mất mẫu nào | Một từ bị đứt đôi, trang nghe thành hai từ: "bay nam" → "bay bay nam" |
| **Vứt mọi khối** tới trước lần đọc đầu tiên của trang, mà lần đọc chỉ tính sau khi đã có một khối cho biết định dạng | Nạp trước quá sớm là mất cả phần nạp lẫn 60–80 ms tiếng đầu câu |
| Chứa đúng **6 khối**, đầy thì vứt khối mới. Cỡ khối do bên ghi chọn | Khối 20 ms chỉ được 120 ms; khối 60 ms được 360 ms |

Từ đó ra ba việc phải làm cùng nhau; thiếu một là hỏng:
1. **Ghi thẳng vào track** bằng `MediaStreamTrackGenerator`. Bơm qua `AudioContext` thì không bao giờ nạp trước được, vì nó chỉ phát đúng nhịp thời gian thực.
2. **Mở khóa rồi mới nạp:** gửi một khối im lặng ngay khi trang nối track, đợi trang đọc ít nhất một nhịp (`prime()`).
3. **Khối 60 ms**, để chịu được lúc trang đứng.

Đo riêng việc 2, mỗi cách 90 lượt, ba cấu hình `AudioContext`: không mở khóa thì 90/90 lượt mất tiếng đầu và 7 lượt đứt từ; có mở khóa thì 0 và 0.
MediaRecorder (Gemini, ChatGPT) và `MediaStreamTrackProcessor` (Claude) không đi qua bộ đệm này. WebRTC chưa xem mã, chỉ biết bài thử đạt.

**Track tự tạo phải chảy liên tục tới khi trang đóng micro, như micro thật.** Claude phải nhận thêm vài khối sau cú bấm dừng mới chịu đóng; ngừng gửi ngay khi nói xong thì lượt nào cũng chậm thêm 85 ms.

**Cách tìm ra, để lần sau dùng lại:** phát tín hiệu đánh số từng mẫu thay cho lời nói, nên biết chính xác chỗ nào chèn câm, chỗ nào mất mẫu; rồi ghi trace Chromium (`disabled-by-default-mediastream`) và so mốc thời gian.

### Bơm âm thanh ngay trong trang (làm lại 26/12/2026)
Bản đầu dùng `AudioContext` + `MediaStreamAudioDestinationNode`; từ 0.24.0 ghi thẳng vào track, xem [02](02-thiet-ke-chi-tiet.md), mục 2. Điều học được:
- **Track giả phải cư xử như micro.** Gemini gọi `applyConstraints` ngay sau khi mở; track tự tạo từ chối và Gemini báo "Unable to access the microphone".
- **Đệm cố định 60 ms không đủ.** Khung đi qua luồng chính của trang; trên ChatGPT có 3/5 lượt bị hụt tiếng. Đệm tự chỉnh thì hết.
- **Trang tự đóng micro mà không ra chữ từng làm Voice bridge lặp mãi** và chặn mọi lượt sau. Giờ dừng sau ba lần.

`MediaStreamTrackGenerator` cho âm thanh là API riêng của Chromium. Dự án chưa hỗ trợ Firefox nên dùng được, nhưng Chrome có thể đổi nó: `getUserMedia` báo lỗi ngay từ lượt đầu là phải xem chỗ này trước.

### Chrome
- Chrome bản chính thức không nhận `--load-extension`; Chromium thì có. Vì vậy kiểm thử dùng Chromium, trang thật phải nạp tay.
- Tắt Developer mode thì extension nạp tay bị vô hiệu ở lần nạp lại kế tiếp.
- Đọc `chrome.storage` lúc nhận lệnh làm lệnh sau vượt lệnh trước. Nạp sẵn vào bộ nhớ.
- Headless Chromium chỉ nhận **một** URL trên dòng lệnh.
- **Dọn ô nhập xong chưa phải là hết.** Trang còn ghi nốt bản chữ cuối 100–300 ms sau khi bấm dừng. Chữ hiện ra mà không có phím thật nào (`isTrusted`) thì không phải người dùng gõ.
- **`sessionStorage` không phải của riêng ta.** Claude chưa đăng nhập thì xóa sạch nó rồi chuyển sang `/login`, nên dấu "tab này của ứng dụng" mất theo và extension bỏ rơi trang. Trang giả không làm vậy, chỉ trang thật mới lộ ra. Nay `background.js` nhớ theo mã tab của Chrome và trao lại.
- **Cửa sổ ẩn kiểu thường làm người dùng mất tab cũ.** Mọi profile trong một thư mục dữ liệu chung một tiến trình. Người dùng đóng hết cửa sổ của mình rồi mở lại, Chrome thấy còn cửa sổ duyệt web của Voice bridge nên không khôi phục phiên. Cửa sổ `--app` không bị tính. Đo trên Chrome 159, profile tạm, Xvfb, bật "tiếp tục từ nơi đã dừng", mỗi ca một lần:

  | Cửa sổ của Voice bridge | Đóng rồi mở lại Chrome | Voice bridge mở lúc Chrome đang tắt |
  |---|---|---|
  | Không có | Đủ tab cũ | |
  | `--new-window` | Chỉ có New Tab, mất tab cũ | Kéo theo tab cũ của người dùng; sau đó họ mở Chrome chỉ thấy New Tab |
  | `--app` | Đủ tab cũ | Chỉ hiện trang chat; sau đó họ mở Chrome vẫn đủ tab cũ |

- Tab nền: `requestAnimationFrame` 0 lần, hẹn giờ 20 ms chỉ chạy 5/150 lần trong 3 giây. Cờ chống làm chậm cứu được hẹn giờ, **không cứu được khung hình**. Vì vậy mỗi trang một cửa sổ riêng, và nhịp chờ lấy từ server.

### Lõi Rust (26/12/2026)
- **Tắt gom gói tin (`TCP_NODELAY`) cho WebSocket nội bộ.** asyncio tự tắt, Tokio thì không. Không tắt thì tin nhỏ trễ thêm khoảng 30 ms, lúc có lúc không, trông như do máy nặng tải.
- **`handy-recorder` chậm trên Linux:** khoảng 340 ms mới có khung đầu, `pw-record` 55–63 ms, đo trên cùng máy. Trong PipeWire thử nghiệm nó còn không đóng được micro sau 5 giây. Vì vậy Linux dùng `pw-record`. Trên Windows và macOS chưa đo.
- **Từ bị lặp ("tam tam") nghĩa là tiếng bị đứt giữa từ**, không phải máy nhận dạng sai. Nguyên nhân đã gặp: micro giao tiếng từng cục, đệm đầu tiên quá mỏng khi trang vừa mở, và bộ đệm của Chromium (ở trên).
- **"Không to" chưa chắc là im lặng.** Nói liền một mạch từ đầu thì mức nền bị đo theo chính giọng nói. Muốn bỏ khung để đuổi kịp phải dùng `surely_quiet`, không dùng `!loud`.

### Đọc chữ
- Với bộ soạn thảo không phải textarea, `innerText` của hai đoạn liền nhau ra **hai** dấu xuống dòng. Phải ghép từng đoạn con.
- Đổi `value` của textarea không tạo thay đổi DOM, `MutationObserver` không thấy; phải đọc lại theo nhịp.
- Chuẩn hóa NFC và bỏ ký tự độ rộng 0, nếu không so sánh chữ tiếng Việt sẽ sai.
- Đừng bấm theo tọa độ (cửa sổ đổi cỡ là trúng nút khác) và đừng đọc bằng Ctrl+A (mất focus là chọn cả trang).
- Extension khác như Grammarly chèn nút và ô nhập vào trang. Phải lọc theo nhãn, đừng đếm vị trí.

### Hyprland
- Nạp lại cấu hình sẽ xếp lại màn hình ảo sát màn hình thật, trừ khi có quy tắc `hl.monitor`.
- `wtype` không kích hoạt phím tắt Hyprland, vì bảng mã phím ảo của nó khác bàn phím thật. Đặt `input.resolve_binds_by_sym = true` trong Hyprland dùng để thử thì được.
- Dán trên Omarchy: `hyprctl dispatch 'o.universal_paste'` tự chọn đúng phím cho terminal.
- Muốn thử chèn chữ mà không đụng người dùng: chạy một Hyprland lồng nhau trong workspace ẩn. `cargo e2e paste` làm đúng việc này. Đặt `XDG_RUNTIME_DIR` riêng và `HYPRLAND_NO_SD_VARS=1`, `HYPRLAND_NO_SD_TARGET=1`, `HYPRLAND_NO_SD_NOTIFY=1` để nó không đụng phiên thật. `sway` không màn hình không chứa được Hyprland 0.57 vì thiếu `xdg_wm_base` bản 6.

### Cửa sổ chat trên Windows và macOS (27/12/2026, RR-02)
Đo trên máy thật của GitHub (`windows-2025`, `macos-15`, `macos-26`) với Chrome và Edge cài sẵn ở đó. Đo lại: `pnpm rust:chat-windows`.

| Cửa sổ | Khung hình mỗi giây | Hẹn giờ 20 ms, mỗi giây | Tin từ server tới chậm nhất |
|---|---|---|---|
| Đang thấy, Windows | 64 | 50 | 2–6 ms |
| Windows: ngoài màn hình, `SW_HIDE`, bị che kín, trong suốt, thu nhỏ | 0 | 1 | 3–219 ms |
| macOS: thu nhỏ, hoặc ẩn cả ứng dụng | 0 | 1 | 247–267 ms |
| macOS: dời ra ngoài màn hình | 58 | 49 | 181–212 ms |

- **Trang ẩn vẫn chạy, theo nhịp của server**, đúng tình trạng mà `page.js` đã được viết cho khi ẩn trên Hyprland. Trang cần được vẽ thật (Gemini) thì phải ẩn cách khác, xem bảng dưới. macOS luôn để ló khoảng 40 điểm ảnh khi dời ra ngoài, nên trang vẫn được vẽ.
- **Nhận đúng cửa sổ:** Windows đặt tên ứng dụng (AUMID) theo địa chỉ lúc mở, `Chrome.claude.ai_/new.Default`, và cắt phần giữa khi quá dài. macOS cho biết địa chỉ trang qua `AXDocument`.
- **Không dặn trước được như Hyprland.** Cửa sổ mới hiện ra và giành con trỏ, rồi mới trả lại được: Windows 40–70 ms, macOS từ 0 tới hơn một giây trên máy ảo chậm.
- **Trình duyệt vừa khởi động thì tự hiện lại cửa sổ vừa bị ẩn**, hơn một giây sau, và giành con trỏ lần nữa. Phải canh thêm vài giây.
- Windows từ chối cho ứng dụng chạy ngầm đổi cửa sổ đang dùng. Chung hàng đợi phím (`AttachThreadInput`) thường là đủ; không thì gửi một phím mã 0 rồi xin lại. `SetForegroundWindow` có lúc báo thành công mà không đổi gì, phải tự xem lại.
- `NSWorkspace` chỉ cập nhật ứng dụng đang dùng khi luồng chính chạy vòng lặp của macOS. `vbctl serve` không chạy vòng đó, nên phải hỏi qua quyền Trợ năng.

**Ẩn mà vẫn được vẽ, trên Windows (28/12/2026, L-S5-06).** Đo trên `windows-2025`, Chrome và Edge giống hệt nhau, có một ứng dụng phóng to che kín màn hình:

| Đặt cửa sổ ở đâu | Khung hình mỗi giây |
|---|---|
| Ngoài màn hình; hoặc dưới ứng dụng phóng to | 0 |
| Trên cùng, giữa màn hình | 64 |
| Trên cùng, ló 1, 4, 7, 8, 9, 10, 12 px ở góc trên bên trái | 64 |

- Ló từ 7 px trở xuống thì màu điểm ảnh ở góc không đổi: Windows chừa viền trong suốt 7 px ở cạnh trái, phải và dưới của cửa sổ. Từ 8 px là bắt đầu thấy.
- **Chromium chỉ tính lại cửa sổ nào bị che khi có cửa sổ khác thay đổi.** Đặt xong rồi đo ngay thì ra con số của chỗ cũ. Hai lần đo đầu ra kết luận ngược nhau vì vậy; phải thu nhỏ rồi phóng to ứng dụng kia sau mỗi lần đặt, và luôn đo kèm ca đối chứng (bị che thì phải ra 0).

**Trình duyệt đứng lúc vừa mở, trên macOS (28/12/2026, L-S8-01, L-S9-02).** Ngăn xếp luồng chính lấy bằng `sample`, máy `macos-26-intel`:

- **Lần đầu Chrome chạy trên một máy mới thì đứng từ 50 giây tới hơn 2 phút** (năm lần đo), không cần ta đụng gì: macOS (`UIIntelligenceSupport`) mở giả mọi menu của ứng dụng, tới menu Chia sẻ thì đợi dịch vụ ShareKit. Trong lúc đó trình duyệt không trả lời qua quyền Trợ năng (lỗi −25204), không nhận lệnh dời hay thu nhỏ, và trang không báo được tình trạng cho engine. Các lần chạy sau trên cùng máy không bị.
- Trên Windows ARM của CI, lần chạy đầu cũng có lúc hỏng, nhưng kiểu khác: tiện ích đã nạp mà Chrome không bật service worker của nó (1 trong 28 lần; lần chạy sau 0 trong 74). Vì vậy `release.yml` cho Chrome chạy một lần rồi mới kiểm.
- **Không trả lời khác với không có cửa sổ.** Danh sách cửa sổ hỏi qua Trợ năng lúc đó ra rỗng. Muốn biết cửa sổ nào đang có thì hỏi `CGWindowListCopyWindowInfo`, không phụ thuộc trình duyệt.
- **"Đã thu nhỏ" chưa phải là đã ẩn.** `AXMinimized` báo đúng ngay, nhưng Chrome còn đợi Dock diễn hoạt ảnh (`minimizeItems` → `waitForTransaction`). Trên máy đó Dock không diễn xong: hệ thống vẽ cửa sổ vẫn thấy cửa sổ 1200×915 nằm nguyên chỗ cũ, và trang vẫn tưởng mình đang hiện. Dời ra ngoài thì xong trong 0,15 giây và không cần Dock.

### Phím trên Hyprland (27/12/2026, đóng L-15 và RR-03)
Ứng dụng **tự gán được phím lúc chạy**, không phải sửa tệp cấu hình của người dùng. Thử trên Hyprland 0.57.2, trong một phiên lồng nhau:

| Câu hỏi | Kết quả |
|---|---|
| Gán phím lúc chạy | `hyprctl eval 'hl.bind("F9", hl.dsp.global("voice-bridge:talk"))'`, 4 ms |
| Nhận nhấn và nhả | Giao thức Wayland `hyprland_global_shortcuts_v1`. Hai sự kiện tới cùng một kết nối nên **luôn đúng thứ tự**, kèm giờ của phím (đồng hồ đều), trễ khoảng 0,06 ms |
| Bấm phím khác, thả phím bổ trợ khi đang giữ | Vẫn nhận được nhả. Gán kiểu `release` thông thường thì có lúc không |
| Nạp lại cấu hình | Mọi thứ gán lúc chạy mất hết. Đang giữ phím thì Hyprland báo nhả ngay. Có sự kiện `configreloaded` ở `.socket2.sock` để gán lại |
| Phím đã có người dùng | `hyprctl binds -j` cho biết, kèm tên. Ta không giành |
| Khóa màn hình | Nhấn thì không tới (không gán cờ `locked`), nhả thì vẫn tới |
| Ứng dụng chết khi đang giữ phím | Lệnh gán còn đó và **nuốt phím**, cờ `auto_consuming` không giúp được. Vì vậy mọi lệnh gán đều có hạn bằng `hl.timer` và được gia hạn: `F9` 15 giây, `Esc` 5 giây và chỉ gán khi đang nghe |

- Hyprland **không báo** màn hình bị khóa. Hỏi `hyprctl monitors -j`: `solitaryBlockedBy` có `LOCK`. Omarchy cũng làm vậy. logind không biết, vì Omarchy không đặt `LockedHint`.
- Không cần cổng `GlobalShortcuts` (`ashpd`): nó chỉ là một lớp bọc quanh đúng giao thức này, mà vẫn không tự gán phím.

### Dán chữ (27/12/2026, L-03)
Tự làm chủ clipboard thì biết **lúc nào có người đọc** (`ext-data-control`, sự kiện `send`). Đo được:

| Ai đọc | Lúc nào |
|---|---|
| Trình lịch sử clipboard của Omarchy (`wl-paste --watch`) | 0,3 tới 3 ms sau khi clipboard đổi, kể cả khi đã đánh dấu nhạy cảm. Đợi 20 ms rồi mới gửi phím dán là phân biệt được |
| foot | Một lần, 5 ms sau phím dán |
| Chromium | **Hai lần**: tiến trình chính dò ngay sau 4 ms, trang đọc thật khi rảnh. Trang bận 1,5 giây thì lần thật cách lần dò 1,5 giây |

- Vì vậy trả clipboard cũ ngay sau lần đọc đầu là **sai**: trang bận sẽ dán ra nội dung cũ. Handy đợi 200 ms sau lần đọc cuối, vẫn không đủ. Ta đợi 200 ms khi đã có hai lần đọc, 2 giây khi mới có một.
- Không ai đọc trong 2 giây là không có ô nào nhận chữ: để chữ ở clipboard và báo, đừng trả nội dung cũ.
- Đã thấy Chromium dò cả khi trang không có ô nào đang chọn, nên "đã đọc" chưa chắc là chữ đã vào ô.
- Trang web chỉ chép được vào clipboard khi có phím bấm thật, vì Wayland đòi số hiệu của sự kiện phím. Bài thử phải gửi `Ctrl+C` bằng `wtype`.

### Khung nổi (27/12/2026, L-09)
- Cửa sổ thường trên Wayland hiện ra là giành focus. Phải dùng lớp nổi (`gtk-layer-shell`, `KEYBOARD_MODE_NONE`): 50 lần hiện và ẩn, cửa sổ đang dùng không đổi lần nào, bấm nút trên khung cũng không đổi.
- Lỗi "bóng ma" lặp lại được: WebKitGTK 2.54 với `WEBKIT_DISABLE_DMABUF_RENDERER=1` (người dùng card NVIDIA hay đặt) chỉ vẽ phần vừa đổi, phần còn lại trong suốt. Mặc định thì không bị. `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1` tránh được lỗi card đồ họa mà vẫn vẽ đủ.
- Phần trong suốt của cửa sổ vẫn chặn chuột của ứng dụng bên dưới, nên cửa sổ phải to đúng bằng phần nhìn thấy.

## 5. Bẫy khi đo và kiểm thử

| Bẫy | Hậu quả |
|---|---|
| Tính giờ từ lúc nạp xong file thay vì lúc nói xong | Độ trễ báo dư khoảng 1,8 giây |
| Trang mô phỏng tắt sẵn khóa autoplay | Che mất lỗi `AudioContext` bị khóa |
| Gọi `reload` nhầm một extension có sẵn của Chromium | Bài thử "đạt" mà không thử gì |
| Profile thử không bật Developer mode | Tưởng cơ chế tự nạp lại bị hỏng |
| Hai bộ thử dùng chung cổng | Lỗi ngẫu nhiên, trông như lỗi sản phẩm |
| Thấy từ bị lặp thì đổ cho máy quá tải | Tải nặng chỉ làm dễ gặp hơn. Đó là lỗi thật, 2,1% số lượt, sửa ở 0.24.0 ([07](07-nhat-ky-cai-tien.md)) |
| Sửa được lỗi hiếm thì chỉ chạy lại đúng bài thử đó | Bản sửa đầu hết đứt từ (540/540) nhưng hỏng 33/48 lượt khi trang bị đứng, vì đệm mỏng hơn trước. Phải thử cả thứ mà cách cũ đang làm tốt |
| Đặt ngưỡng của bài thử bằng đúng thời gian chờ tối đa trong mã | Ngưỡng 12 giây che mất một lỗi làm chờ đủ 12 giây. Đặt theo thời gian đáng lẽ phải có |
| Trang giả mang tên trang thật nhưng đọc micro theo cách khác | Tưởng Claude nghe bằng WebAudio, và không thấy bản mới làm Claude chậm đi. Trang giả `claude` nay đọc đúng cách của trang thật |
| So độ trễ với số đo của buổi khác | Không biết chậm do mã hay do máy chủ. Đo xen kẽ cũ, mới, cũ, mới trong cùng buổi mới kết luận được |
| Đo vài chục lượt với lỗi 1–2% | 134 lượt đều đạt vẫn có thể do may. Cần khoảng 300 lượt không lỗi mới loại được mức 1% |
| So danh sách tên phép thử giữa hai bộ | Tên khớp chưa có nghĩa là có thử: bốn phép về micro ảo luôn đạt trên bản Rust vì bản đó không có micro ảo |
| Môi trường khởi động dở không được dọn | Lần chạy sau hỏng dây chuyền |
| `pkill -f` theo mẫu rộng | Giết nhầm server khác, hoặc chính lệnh đang chạy |
| Người dùng bấm F9 đúng lúc agent đang chạy `file` | Lượt thử bị cắt ngang. Đã chặn: `stop` chỉ dừng lượt thu từ micro |
| Thử dán bằng ứng dụng rảnh | Không bao giờ thấy lỗi dán ra nội dung cũ. Phải làm trang bận thật rồi mới dán |
| Trang giả trả lời tức thì | Trạng thái "đang xử lý" không kịp hiện, bài thử lúc đạt lúc không |
| Chạy server từ phiên của agent | Phiên bị ngắt thì server tắt theo |
| Hỏi "còn chạy không" bằng `pgrep` trơn trong container CI | PID 1 của container là `tail -f /dev/null`, không dọn tiến trình chết. Xác (trạng thái Z) do bước trước để lại bị đếm là đang chạy. Lọc trạng thái: `pgrep -r D,I,R,S,T,t` |

Cách làm tốt: "nhận dạng" bằng nốt nhạc. Biết chính xác từ nào mất, mất bao nhiêu ms đầu và cuối, không phụ thuộc chất lượng nhận dạng.

## 6. Giả thuyết đã bị bác bỏ

Ghi lại để không ai đi lại đường cũ.

| Từng nghĩ | Thực tế |
|---|---|
| Gemini cụt vì đọc chữ quá sớm | Chờ thêm 4,5 giây chữ không về thêm |
| Gemini cụt vì trang tự đóng micro khi nghỉ | Micro vẫn mở suốt lượt |
| Phải dạy công thức cho từng trang | Bốn trang đều tự dò được |
| Cửa sổ ẩn là đủ cho mọi trang | Gemini cần được vẽ thật |
| Trên Mac Intel, cửa sổ chat còn hiện vì ẩn nhầm cửa sổ khác | Ẩn đúng cửa sổ, nhưng Dock không thu nhỏ xong nên nó vẫn nằm trên màn hình |
| Bù `IntersectionObserver`, `ResizeObserver`, kết thúc hoạt ảnh sẽ cứu Gemini | Không đủ, đã gỡ bỏ cho gọn mã |
| Kết nối nhận dạng đóng lại là dấu hiệu hết chữ | Claude giữ kết nối mở; phải dựa vào tin kết thúc |
| Micro ồn thì phải nâng ngưỡng | Ồn là ù trầm; lọc bỏ âm trầm mới đúng |
| PipeWire bị treo khi không lượt nào chạy | PipeWire khỏe; lệnh bị gửi nhầm profile Chrome |
| Đứt từ vì tin tới trễ nên xếp lịch hụt | Đệm của ta luôn còn từ 59 ms ở mọi lượt hỏng. Chỗ hụt nằm sau đó, trong Chromium |
| Ghi thẳng vào track và nạp trước 60 ms là đủ | Phần nạp trước bị vứt hết vì gửi quá sớm; vẫn hỏng 6/402 lượt |
| Báo giả là cửa sổ ẩn vừa có con trỏ (`WM_ACTIVATE`, `WM_SETFOCUS`) thì Chrome trên Windows nhận được phím ta gửi | Tùy từng cửa sổ: cái thì luôn nhận, cái thì không bao giờ, sáu trình tự đều vậy. Ba lần đo đầu tình cờ trúng nên tưởng đã có quy luật. Đã bỏ, vì không trang nào cần phím thật |
| Điều khiển qua DevTools cho chắc | Tác giả MicPipe báo từng bị bắt xác minh; quyền `debugger` cũng quá rộng |

## 7. Quy tắc bất biến khi sửa mã

- Không bấm nút nào chưa qua `danger()`, `stopBtn()` hoặc `autoStart()`.
- Không gán thẳng `value` / `innerHTML`.
- Mọi bước chờ trong một lượt phải qua `during()`, để hủy và mất kết nối luôn có tác dụng.
- Mọi lối thoát của một lượt đều phải đóng micro và gửi `clean`.
- Trang chat không bao giờ được nhận tiếng từ micro thật. Ở chế độ bơm trong trang, `page.js` có mở micro thật để Chrome không khóa âm thanh, nhưng giữ track đó cho riêng mình và đóng khi hết lượt.
- Không `if` theo tên miền trong `page.js`.
- Không ghi nội dung nói vào tệp số đo.
