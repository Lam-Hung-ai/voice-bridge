# Thiết kế chi tiết (low level)

Mô tả mã của bản extension **0.21.3**. Tham chiếu theo **tên hàm** thay vì số dòng để không lỗi thời. Đọc [01-thiet-ke-tong-the.md](01-thiet-ke-tong-the.md) trước.

Mục lục: [1 Tệp](#1-tệp) · [2 Âm thanh](#2-âm-thanh-daemonpy) · [3 Vòng đời lượt nói](#3-vòng-đời-lượt-nói-daemonpy) · [4 Giao thức](#4-giao-thức) · [5 Trong trang](#5-trong-trang-extpagejs) · [6 Extension](#6-extension-backgroundjs-bridgejs) · [7 Máy khách và Hyprland](#7-máy-khách-và-hyprland-websttpy) · [8 Thời hạn](#8-bảng-thời-hạn) · [9 Dữ liệu](#9-dữ-liệu-trên-đĩa-và-biến-môi-trường) · [10 Kiểm thử](#10-kiểm-thử)

## 1. Tệp

| Tệp | Vai trò | Chạy ở đâu |
|---|---|---|
| `webstt.py` | Máy khách dòng lệnh, chỉ dùng thư viện chuẩn, khởi động ~20 ms | `/usr/bin/python3 -IS`, mỗi lần nhấn phím |
| `daemon.py` | Server | `uv run --script` (cần `websockets`) |
| `start.sh` | Dựng tmux hai tab `server`, `test` | |
| `ext/manifest.json` | MV3. `key` cố định nên ID luôn là `amhcioodpgpempepjkchdoaodfhaedjg` | Chrome |
| `ext/background.js` | Service worker: định tuyến, kho công thức | Chrome |
| `ext/bridge.js` | Content script, isolated world | Tab `#webstt` |
| `ext/page.js` | Content script, **MAIN world**, `document_start` | Tab `#webstt` |
| `test/run.py`, `server.py`, `www/` | Kiểm thử trên trang mô phỏng | |

## 2. Âm thanh (`daemon.py`)

Định dạng xuyên suốt: PCM s16 mono 48 kHz, khung **20 ms** (`FRAME` = 1920 byte).

```
micro thật ─pw-record─▶ capture() ─▶ Audio.f[] ─▶ Player.next() ─ống 4 KB─▶ pw-cat ─pw-link─▶ webstt:input_MONO ─▶ Chrome
```

### Micro ảo
`create_mic()` tạo node `support.null-audio-sink`, `media.class=Audio/Source/Virtual`, `object.linger=true`, `priority.session=1` (thấp, để không giành làm mặc định khi có micro thật). `ensure_mic()` chạy trước mỗi lần thử vì PipeWire có thể khởi động lại.

### `Audio`: bản thu của một lượt
Giữ **mọi khung** của lượt để phát lại được, kèm độ to từng khung (`lv`). `loud(i)` so độ to với ngưỡng **hiện tại**, nên khi biết rõ nền hơn thì các khung cũ cũng được xét lại.

```
level()  gộp 4 mẫu một (12 kHz) → lọc bỏ dưới 200 Hz (Butterworth bậc 2) → RMS
nền  = p5,  giọng = p95       trên 250 khung gần nhất, tính lại mỗi 5 khung, sau 25 khung đầu
ngưỡng = max(QMIN=40,  min( max(RISE=1,7 × nền, giọng / DEEP=20),  max(giọng / 4, 1,4 × nền) ))
```
- **Lọc dưới 200 Hz** là phần quan trọng nhất: tiếng ù của quạt, bàn, micro nằm hết ở đó và to hơn cả giọng ([04](04-kinh-nghiem.md), mục 4).
- `giọng / 20`: tiếng động trong phòng nhỏ hơn giọng chính 20 lần thì bỏ qua.
- Trần `giọng / 4`: một câu nói liền không bị coi là tiếng ồn. `1,4 × nền`: cả lượt chỉ có tiếng nền thì không bị coi là có lời.

`speech` là đúng khi có từ 4 khung có tiếng. Mỗi khung mất khoảng 0,07 ms tính toán.

Hai cờ: `stopped` (đã nhả phím và lấy hết phần kẹt trong bộ đệm micro), `closed` (không còn khung mới).

### `capture()`: thu
- Micro: `pw-record` với `node.dont-fallback` và `node.dont-reconnect`, để rút micro thì báo lỗi thay vì âm thầm đổi thiết bị.
- `file`: giải mã hết rồi phát ra **đúng nhịp thời gian thực**; hết file coi như nhả phím.
- Sau khi nhả phím: bỏ qua 2 khung (còn nằm trong bộ đệm), rồi dừng khi đã im 120 ms (`HANG`) hoặc quá 300 ms (`POST`). Dứt lời từ trước khi nhả thì chỉ mất khoảng 60 ms; số thật nằm ở `thu_them`.

### `Player`: phát vào micro ảo
Mỗi lần thử một luồng và một tiến trình `pw-cat`. Ống 4 KB nên lệnh ghi bị chặn đúng theo nhịp phát, không cần đồng hồ riêng. Ghi **im lặng** cho tới khi có cả `open` (trang đang nghe) và `linked` (đã nối dây).

| Cơ chế | Cách làm |
|---|---|
| Đuổi kịp khi trễ | Còn dồn quá 4 khung và đang im thì bỏ khung im lặng; vẫn chừa 60–120 ms ranh giới câu và 60 ms trước âm kế tiếp |
| Chống giật | `CUSHION`=4 khung (80 ms). Cạn đệm thì gom đủ 3 khung rồi mới phát tiếp. Hụt giữa lúc có tiếng thì tăng `gaps` → `hut_tieng` |
| Biết đã phát hết | `check()`: khung `last_loud + 1 + HANG` đã phát được ít nhất `tail` khung |
| Tua lại | `rewind()`: trang tự đóng micro thì lùi về chỗ nghỉ gần nhất, tối đa 1 giây |
| Tắt | `close()` giết `pw-cat` **từ bên ngoài**. Chưa nối dây thì luồng kẹt ở `write()`, không tự thấy cờ `dead` |

`tail` = `max(TAIL=5, TRAIL[host]/20 − HANG)`. `TRAIL` hiện chỉ có Gemini, 600 ms.

Vì vậy phần "xả" sau **âm cuối** khoảng **220 ms** (HANG 120 + TAIL 100) cộng phần tồn đọng. Dứt lời rồi mới nhả phím thì phần lớn khoảng này đã trôi qua, `xa` chỉ còn 50–90 ms.

### `PagePlayer`: phát thẳng vào trang (bản Python mặc định tắt, lõi Rust sẽ chỉ dùng cách này)
Bật bằng `WEBSTT_INPUT=page`, đặt cho server hoặc cho từng lệnh của máy khách. Không dùng PipeWire ở đầu phát, nên dùng được cho mọi hệ điều hành.

```
Player.next() ─ tin pcm, 50 khung/giây ─▶ background ─▶ bridge ─▶ page.js play() ─ xếp lịch ─▶ AudioContext (sinkId none) ─▶ track ─▶ trang
              ◀─ tin pos: đã phát tới khung nào, còn đệm bao nhiêu ─
```
- Dùng chung logic với `Player` (bỏ im lặng, tua lại, biết đã phát hết), chỉ khác đầu ra. `check()` dùng số khung trang **đã phát thật**, nên đệm cuối chỉ 2 khung thay vì 5.
- **Đệm tự chỉnh** (`recipe.lead`, 60–240 ms): bằng mức tới muộn nhất đã thấy cộng 30 ms, tăng ngay, giảm từ từ. Tin đi qua luồng chính của trang, trang bận lâu hơn mức đệm là hụt tiếng.
- **Đuổi kịp:** đệm dày hơn mức cần thì bỏ bớt khung im lặng.
- `likeMic()`: track tự tạo phải cư xử như micro thật; trang gọi `applyConstraints` mà bị từ chối là bỏ cuộc.
- Chrome **khóa** `AudioContext` tới khi có thao tác thật, trừ khi trang đang thu micro thật. Nên `warm()` gọi `openReal()`: mở kèm micro mặc định trong suốt lượt, không đưa track đó cho trang, và `run()` đóng nó bằng `closeReal()` ở mọi lối thoát. Máy không có micro thì bỏ qua bước này. Phím F24 trên Hyprland vẫn là đường dự phòng.
- Số đo thêm: `dem_trang_ms` (đệm thấp nhất, cao nhất), `dem_dat_ms`, `hut_luc_im` (hụt lúc im lặng, vô hại).

## 3. Vòng đời lượt nói (`daemon.py`)

- `Turn`: một lần nhấn phím. Có `audio`, `plan` (danh sách trang sẽ thử), `result` (Future).
- `Attempt`: một lần thử trên một trang. Có `id` duy nhất (khởi từ thời gian, nên không trùng khi server khởi động lại).
- `self.rec` lượt đang thu · `self.at` lần thử đang chạy · `self.lock` chỉ một lần thử tại một thời điểm, vì chỉ có một micro ảo.

### Chọn trang: `plan()`
- Có chỉ định trang: `[h, h]`, tức thử lại một lần trên chính nó.
- Không chỉ định: xếp theo (vừa hỏng trong 10 phút, chưa sẵn sàng, thứ tự `PREFER` = Claude, Grok, ChatGPT, Gemini).

### `drive()`: thử lần lượt
Chuyển sang trang kế tiếp khi lỗi. Dừng sớm khi: đã hủy; **hai** trang trả trống (coi như không có lời nào). Còn giữ `t.best` (bản bị nghi thiếu) thì trả bản đó kèm `nghi_thieu`.

### `attempt()`: vòng lặp điều khiển, mỗi 25 ms hoặc khi có tin
Tính lại **trạng thái mong muốn** từ đầu ở mỗi vòng rồi gửi `tick`:

| `want` | Khi nào |
|---|---|
| `cancel` | Đã hủy, hoặc hết thu mà không có tiếng nói |
| `more` | Trang tự đóng micro và còn tiếng chưa phát |
| `end` | Đã phát hết (`drained`), hoặc trang tự đóng và không còn gì để phát |
| `run` | Còn lại |

Thứ tự xét tin quan trọng: xét `reply` **trước** `clean`, vì hai tin có thể về cùng lúc.

### Nghi thiếu chữ: `sparse()`
Có từ 2,5 giây tiếng trở lên mà dưới **8 ký tự/giây** (chữ Hán, Nhật, Hàn nhân 2,5). Nếu trang kế tiếp khác trang này và lượt dưới 20 giây thì phát lại sang đó, sau cùng lấy bản dài hơn. Số đo thật: lượt cụt 2,5–6, lượt đủ từ 12.

### Phím thật: `key()`
Gửi phím tới **đúng cửa sổ** qua `hyprctl dispatch hl.dsp.send_shortcut`, không đổi focus của người dùng. `F24` để mở khóa âm thanh, `space` để nhấn nút đang focus.

## 4. Giao thức

### Máy khách ↔ server: Unix socket, một dòng JSON mỗi chiều
Gửi `{"op", "site"?, "file"?}`. `op`: `status start stop cancel retry last file trace learn inspect forget key`. Trả `{"type": "ok|result|learned|status|error", ...}`. `stop` chỉ trả lời khi đã có chữ.

### Server ↔ extension: WebSocket
Mỗi profile Chrome có extension là **một kết nối riêng**. `self.owner[host]` cho biết kết nối nào giữ tab đó; lệnh chỉ gửi tới kết nối ấy.

| Chiều | Tin | Ý nghĩa |
|---|---|---|
| → | `begin {id, host, learn, trace}` | Bắt đầu. `background.js` gắn thêm `recipe` |
| → | `tick {id, host, want, next}` | Trạng thái mong muốn. `next`: có lượt khác đang chờ, dọn nhanh |
| → | `pcm {id, host, n, first, d}` | Một khung âm thanh, chỉ khi `input=page` |
| → | `inspect`, `forget`, `focus` | Chẩn đoán |
| → | `ping` mỗi 15 giây, `reload` | Giữ service worker thức; nạp mã mới |
| ← | `tabs {hosts, version}` | Danh sách tab |
| ← | `info {host, ready, start, mic, active, visible}` | Tình trạng trang |
| ← | `mic {id, open}` | Trang bắt đầu nghe, hoặc tự đóng giữa lượt |
| ← | `result {id, text, ms, api, uses}` / `error {id, error, retry}` | Kết quả |
| ← | `late {id, text}` | Trang ra thêm chữ sau khi đã trả |
| ← | `clean {id, clean, reload}` | Trang đã về trạng thái nghỉ; `reload`: sắp tự tải lại |
| ← | `pos {id, i, n, gaps, lead, want}` | Trang đã phát tới đâu, chỉ khi `input=page` |
| ← | `need {id, key}` | Xin một phím thật |
| ← | `draft`, `gone`, `state`, `trace`, `learned` | Sao lưu nháp, mất tab, nhật ký |

Trong tab, `bridge.js` và `page.js` trao đổi bằng `postMessage({webstt: 'in'|'out', m})`.

## 5. Trong trang (`ext/page.js`)

Không có dòng nào riêng cho từng trang. Thoát ngay nếu tab không có `#webstt` hoặc `sessionStorage.webstt`.

### Nền
- **Khung hình**: bọc `requestAnimationFrame`; không có khung thật thì tự gọi sau 32 ms (đang có lượt) hoặc 250 ms (rảnh).
- **Chờ**: `until(fn, ms, err)` thức dậy theo `tick` của server, thay đổi DOM, hoặc tối đa 100 ms. `during(j, ...)` như trên nhưng ném lỗi ngay khi bị hủy, có lỗi nghiêm trọng, hoặc **mất nhịp server 5 giây**. Mọi bước trong lượt phải dùng `during`.

### Tìm phần tử
| Hàm | Quy tắc |
|---|---|
| `find(mô tả)` | Chấm điểm: 3 điểm cho mỗi dấu hiệu mạnh trùng (`id`, `data-testid`, `aria-label`, `name`, `title`, icon), 1 điểm cho `class`. Phải có ít nhất một dấu hiệu mạnh; ngang điểm thì trả `null` |
| `composer()` | Ô nhập: ưu tiên ô mà người dùng bấm trúng (`elementFromPoint`), rồi tới ô rộng nhất |
| `layers()` | Các ô nhập chồng lên nhau, coi như một: đọc ô nhiều chữ nhất, dọn hết |
| `autoStart()` | Từ ô nhập đi dần ra ngoài tối đa 14 tầng, lấy nút duy nhất có nhãn kiểu đọc chính tả và không phải voice mode |
| `stopBtn()` | Theo thứ tự: công thức → nhãn "đọc chính tả + xong" → "đọc chính tả + dừng" → chính nút bắt đầu → nút "dừng" mới xuất hiện → nút "xong" mới xuất hiện, **chỉ khi ô nhập trống** |
| `resting()` | Trang đã nghỉ: nút bắt đầu hiện lại, không khóa, cùng nhãn. **Không so `id`** |

Bộ từ nhận nhãn: `DICT`, `VOICE`, `CANCELS`, `SENDS`, `DONE`, `STOPS` (Việt, Anh, một phần Trung). Giao diện ngôn ngữ khác thì bổ sung ở đây hoặc dùng `learn`.

### Micro
`getUserMedia` của tab luôn được đổi sang thiết bị tên `webstt` (`deviceId: exact`), tắt khử vọng và lọc ồn. Gọi ngoài lượt thì track bị dừng ngay. Các hook khác chỉ để **quan sát**:

| Hook | Để biết |
|---|---|
| `MediaStreamTrack.stop/clone`, `MediaRecorder.stop` | Micro đã đóng chưa (`live()`) |
| `MediaRecorder.start`, `WebSocket.send` (gói lớn), `RTCPeerConnection` nối xong | Trang **thật sự nghe** (`ready`) |
| Tin về trên WebSocket đang chở âm thanh | Máy chủ báo hết chữ chưa (`shapes`, `endAt`). Chỉ xem **hình dạng** tin: tên trường, loại tin, đúng/sai |
| `AudioContext.createMediaStreamSource` | `AudioContext` có bị khóa không |
| `SpeechRecognition.start` | Truyền track micro ảo vào Web Speech |

### Các bước của một lượt: `doJob()`
1. `startMic()`: tìm ô nhập → dọn → tìm nút → `press()` (chuỗi `pointerdown` … `click`). Trang không xin micro trong 1,5 giây thì thử `pressReal()` (phím cách thật); không được thì bấm lại một lần.
2. `untilHearing()`: mở khóa `AudioContext` nếu cần, đợi `ready`. Trang không cho dấu hiệu thì ghi `silentReady` để lần sau chỉ đợi 120 ms.
3. Báo `mic open`, chờ `want=end` hoặc micro tự đóng.
4. Tự đóng giữa lượt: thu phần chữ đã có vào `parts`, chờ `more` rồi quay lại bước 1. Các đoạn được nối bằng dấu cách. Ba lần liền tự đóng mà không ra chữ thì báo lỗi để chuyển trang.
5. `stopMic()`: bấm dừng. Micro không đóng sau 1,2 giây thì thử phím thật, sau 2,5 giây nữa thì đóng hộ.
6. `harvest()`: chờ chữ xong (bên dưới) → `result`.
7. Theo dõi thêm 900 ms → `late` nếu có, `recipe` mới.
8. `run()` luôn dọn: đóng track, xóa ô nhập, báo `clean`. Kẹt thì tải lại trang, tối đa một lần mỗi 20 giây.

### Khi nào chữ đã xong: `harvest()`
Luôn cần **trang đã nghỉ** (`resting`), rồi:

| Trang | Điều kiện trả chữ | `chot` |
|---|---|---|
| Có tin báo hết chữ đã học (`recipe.end.n ≥ 3`) | 90 ms sau tin đó hoặc sau lần chữ đổi cuối | `tin kết thúc` |
| Như trên nhưng tin chưa tới | Đợi thêm: chữ đứng yên 1,5 giây trở lên. Mạng chậm không làm cụt câu | `đứng yên` |
| Không có tin báo, chữ đã đổi sau khi dừng | Chữ đứng yên `settle` | `đứng yên` |
| Không có tin báo, chữ chưa đổi | Chữ đứng yên `tail`, lâu hơn vì bản cuối có thể chưa về | `đứng yên` |

Không thấy tín hiệu nghỉ: 4 giây. Nghỉ mà không có chữ: 3,5 giây (0,6 giây nếu đã có tin báo hết).

**Học tin báo hết chữ.** Đó là loại tin chỉ đến **đúng một lần, sau cùng**, và khác loại tin chở chữ. Ba lượt liền giống nhau mới dùng. Một lượt khác đi, hoặc có chữ muộn, là học lại từ đầu. Nhờ vậy không cần dòng nào riêng cho từng trang. Đã thấy ở Claude: `{type=TranscriptStreamEnd,outcome,complete=true}`.

Tự học `settle` và `tail` sau mỗi lượt (`gap`: khoảng nghỉ dài nhất giữa hai lần chữ đổi; `after`: lần đổi cuối cách lúc dừng bao lâu; `busy`: trang có hiện trạng thái đang xử lý):

```
đích settle = kẹp(gap × 2,5 + 100;  sàn 180 nếu busy, 300 nếu không;  trần 1500)
đích tail   = 250 nếu busy;  ngược lại kẹp(after × 1,5 + 250; 600; 2000)
đích cao hơn hiện tại → tăng ngay;  thấp hơn → tiến 1/3 quãng đường mỗi lượt
có chữ muộn (late)    → settle × 2, tail × 1,5, quên tin báo hết chữ
```

### Công thức (`chrome.storage.local[host]`)
```json
{ "api": "getUserMedia", "uses": ["WebSocket"], "start": {"tag","icon","attrs"}, "stop": {…}, "output": {…},
  "hold": false, "silentReady": false, "trusted": false, "settle": 400, "tail": 600,
  "end": {"shape": "{type=TranscriptStreamEnd,…}", "n": 9} }
```
`trusted`: trang cần phím thật. Chỉ bật khi **thấy** cú bấm thật tới nút và trang phản ứng.

### Xóa ô nhập: `clear()`
Thang có kiểm tra: chọn hết + `execCommand('delete')` → `beforeinput deleteContentBackward` → `execCommand` lần nữa. **Không bao giờ gán `value` hay `innerHTML`** (React sẽ giữ lại dữ liệu cũ).

## 6. Extension (`background.js`, `bridge.js`)

- Nối lại WebSocket: 0,5 giây, tăng dần tới 5 giây; báo thức mỗi 30 giây phòng khi service worker ngủ.
- Công thức nạp **một lần** vào bộ nhớ. Đọc kho lúc `begin` sẽ làm lệnh sau vượt lên trước.
- Một tên miền chỉ giữ tab mới nhất.
- **Tự nạp mã mới**: server so `version` với `ext/manifest.json`; khác thì gửi `reload` → `chrome.runtime.reload()` → `bridge.js` thấy ngữ cảnh mất, đợi 2,5 giây rồi tải lại tab. Cần Developer mode bật.

## 7. Máy khách và Hyprland (`webstt.py`)

- `open`: mở cửa sổ kiểu ứng dụng `--app=URL#webstt` (không dùng cửa sổ thường, xem [04](04-kinh-nghiem.md), mục Chrome), dò cửa sổ vừa xuất hiện, chuyển vào `special:webstt`, trả focus. Lưu địa chỉ cửa sổ để `key()` dùng.
- Gemini (`NEED_FRAMES`): tạo output headless `WEBSTT` 1280x800@15 ở tọa độ −20000, chuyển cửa sổ sang đó.
- `press` / `release` / `toggle`: gọi `start` / `stop`, một thông báo cập nhật tại chỗ.
- `insert()`: nhớ cửa sổ lúc **nhả phím**. Cửa sổ đã đổi thì chỉ để chữ ở clipboard. Còn đúng cửa sổ: lưu clipboard cũ (tệp, ảnh, chữ) → `wl-copy --sensitive` → `o.universal_paste` của Omarchy (tự chọn phím dán cho terminal), không có thì `Ctrl+V` → đợi 400 ms → trả clipboard cũ.
- Thêm một dấu cách sau mỗi lượt (`WEBSTT_SUFFIX`). Dấu chấm cuối lượt đã được server bỏ từ trước (`no_dot()`, giữ `?`, `!`, `...`, `v.v.`).

## 8. Bảng thời hạn

| Ở đâu | Việc | Hạn |
|---|---|---|
| Server | Vòng lặp điều khiển | 25 ms |
| | Chờ tab: bình thường / vừa mất kết nối hoặc lần thử sau | 0,5 / 12 giây |
| | Trang không mở được micro | 15 giây |
| | Từ `end` tới có kết quả | 35 giây |
| | Đã có kết quả, chờ trang dọn | 12 giây |
| | Lỗi, chờ trang dọn trước khi thử tiếp | 6 giây |
| | Một lượt dài nhất | 10 phút |
| Trang | Tìm ô nhập / nút bắt đầu / nút dừng | 5 / 3 / 1,5 giây |
| | Trang phải xin micro sau khi bấm; micro phải mở | 1,5; 6 giây |
| | Đợi trang thật sự nghe: thường / WebRTC / đã biết là không có dấu hiệu | 700 / 3000 / 120 ms |
| | Chờ chữ tối đa | 30 giây |
| | Mất nhịp server thì tự hủy | 5 giây |

## 9. Dữ liệu trên đĩa và biến môi trường

| Đường dẫn | Nội dung |
|---|---|
| `$XDG_RUNTIME_DIR/webstt.sock` | Socket lệnh. Thiếu biến này thì dùng `/run/user/<uid>` |
| `….sock.lock` / `.windows` / `.nid` | Khóa một phiên bản / địa chỉ cửa sổ / ID thông báo |
| `~/.local/state/webstt/turns.jsonl` | Số đo từng lượt, **không có nội dung nói** |
| `~/.local/state/webstt/o-nhap-cu.txt` | Chữ lạ tìm thấy trong ô nhập, quyền 0600 |
| `~/.config/hypr/bindings.lua` | Phím `F9` và quy tắc màn hình ảo. **Nằm ngoài dự án**, cài theo tài liệu 03 |

| Biến | Tác dụng |
|---|---|
| `WEBSTT_PROFILE`, `WEBSTT_BROWSER`, `WEBSTT_VISIBLE` | Profile Chrome, lệnh trình duyệt, không ẩn cửa sổ |
| `WEBSTT_SUFFIX` | Ký tự thêm sau mỗi lượt |
| `WEBSTT_PORT`, `WEBSTT_SOCK`, `WEBSTT_STATS`, `WEBSTT_EXT` | Dùng cho kiểm thử. Đổi cổng phải sửa cả `background.js` |
| `WEBSTT_INPUT` | `pipewire` (mặc định) hoặc `page` (thử nghiệm, mục 2) |
| `WEBSTT_TAIL`, `WEBSTT_TRAIL` | Dò thông số im lặng cuối |

## 10. Kiểm thử

`test/run.py [nhóm…]`, khoảng 1 phút. Mỗi nhóm có PipeWire, Xvfb, Chromium, server và cổng riêng nên chạy song song, không đụng máy thật.

Trang mô phỏng (`www/d.html`) nhận tham số trên URL để giả từng kiểu trang và lỗi. "Nhận dạng" là **đo cao độ**: mỗi từ là một nốt, nên biết chính xác từ nào mất và mất bao nhiêu ms đầu, cuối.

| Nhóm | Kiểm tra |
|---|---|
| `kieu_a`, `kieu_b`, `kieu_c` | MediaRecorder · AudioWorklet nhấn giữ trong shadow DOM · WebRTC |
| `loi1` | Trang tự ngắt, tab tải lại, micro ảo bị xóa, hủy liên tục, hai lượt gối nhau, server thứ hai |
| `loi2` | Nút hỏng và chuyển trang, trang chỉ nhận cú bấm thật, chữ về muộn |
| `ket` | Học tin báo hết chữ, mạng chậm, trang thôi gửi tin đó, chữ đến sau cả tin đó |
| `loi3` | Server chết, tự nạp mã mới, hai profile, `Ctrl+C` giữa lượt |
| `khoa` | Bơm trong trang khi Chrome còn khóa âm thanh: không cờ autoplay, không ai bấm vào trang; đường bơm hỏng thì báo ngay |
| `mic` | `start`/`stop` với micro giả, rút micro giữa lượt |
| `ben` | 24 lượt liên tiếp, rò rỉ bộ nhớ và tệp mở |
| `claude` `grok` `chatgpt` `gemini` | Độ trễ, với độ trễ mô phỏng theo số đo thật. `tên@N` đặt `TAIL=N` |
| `hypr` | Cửa sổ ẩn trên Hyprland **thật**. Không chạy mặc định, phải gọi riêng |

**Đạt ở đây chưa có nghĩa là chạy trên trang thật.** Xem bài học số 1 ở [04-kinh-nghiem.md](04-kinh-nghiem.md).
