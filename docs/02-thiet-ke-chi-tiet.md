# Thiết kế chi tiết (low level)

Mô tả **lõi Rust** (bản chính) và extension **0.27.0**. Bản Python là dự phòng, để đối chiếu; phần nào chỉ của nó đều ghi rõ. Tham chiếu theo **tên hàm** thay vì số dòng để không lỗi thời. Đọc [01-thiet-ke-tong-the.md](01-thiet-ke-tong-the.md) trước.

Mục lục: [1 Tệp](#1-tệp) · [2 Âm thanh](#2-âm-thanh) · [3 Vòng đời lượt nói](#3-vòng-đời-lượt-nói) · [4 Giao thức](#4-giao-thức) · [5 Trong trang](#5-trong-trang-extpagejs) · [6 Extension](#6-extension-backgroundjs-bridgejs) · [7 Máy khách và Hyprland](#7-máy-khách-và-hyprland) · [8 Thời hạn](#8-bảng-thời-hạn) · [9 Dữ liệu](#9-dữ-liệu-trên-đĩa-và-biến-môi-trường) · [10 Kiểm thử](#10-kiểm-thử)

## 1. Tệp

| Tệp | Vai trò | Chạy ở đâu |
|---|---|---|
| `crates/core/src/` | Logic thuần: `audio.rs` nghe ra tiếng nói, `pacer.rs` nhịp phát, `sources.rs` chọn trang, `text.rs` xử lý chữ, `error_code.rs` mã lỗi, `talk_key.rs` giữ hay chạm phím, `shortcut.rs` tổ hợp phím, `paste.rs` lúc nào trả clipboard | Trong engine |
| `crates/engine/src/engine/` | `mod.rs` trạng thái chung và lệnh, `pages.rs` trang chat và extension, `capture.rs` thu tiếng, `drive.rs` điều khiển một lượt trên trang, `memory.rs` nối lượt với lịch sử, `report.rs` báo trạng thái | `vbctl serve` |
| `crates/engine/src/history/` | Kho lịch sử: `mod.rs` thread riêng nhận việc, `store.rs` SQLite và tệp âm thanh | Trong engine |
| `crates/engine/src/turn.rs`, `state.rs` | Một lượt nói và một lần thử; trạng thái gửi cho giao diện | `vbctl serve` |
| `crates/engine/src/server.rs` | Socket lệnh và WebSocket | `vbctl serve` |
| `crates/engine/src/client.rs` | Gọi engine: `Client::ask`, `Client::watch` | Bên gọi |
| `crates/engine/src/dictation.rs` | Một hàng đợi cho phím, nút, khóa màn hình, máy ngủ; chữ đi đâu | Trong engine |
| `crates/engine/src/notifier.rs` | Thông báo của hệ thống khi không có khung nổi | `vbctl serve` |
| `crates/engine/src/chat_pages.rs` | Mở, ẩn, hiện, đóng cửa sổ chat, và nhớ cửa sổ nào của trang nào | Engine và `vbctl` |
| `crates/engine/src/engine/sources.rs` | Nguồn đã chọn: mở sẵn, mở lại khi nhấn phím, đưa ra để đăng nhập | Trong engine |
| `crates/engine/src/browsers.rs` | Tìm trình duyệt và profile, chỉ đọc tên | Ứng dụng |
| `crates/engine/src/main.rs` | Lệnh `vbctl`: đọc tham số, in kết quả | Bên gọi |
| `crates/engine/src/desktop/`, `mic/` | Phần riêng từng hệ điều hành. `desktop` gồm `ChatWindows` (cửa sổ chat) và `UserDesktop` (phím, clipboard, dán, khóa màn hình, thông báo): `hyprland/`, `logind.rs`, `portable.rs` cho Windows và macOS | |
| `crates/native/` | Vài lời gọi hệ điều hành không thư viện an toàn nào có. **Crate duy nhất được dùng `unsafe`** | |
| `src-tauri/src/overlay.rs`, `src/features/overlay/` | Khung nổi: cửa sổ, và phần vẽ | Ứng dụng desktop |
| `src/features/history/` | Màn hình lịch sử: sao chép, thử lại, khôi phục | Ứng dụng desktop |
| `src-tauri/src/preferences.rs`, `src/features/settings/` | Cài đặt: đọc, đổi, ghi tệp, báo engine | Ứng dụng desktop |
| `crates/engine/src/browsers.rs` | Trình duyệt và profile đang có trên máy, cho cả ba hệ. Chỉ đọc tên profile | Trong ứng dụng, chưa nối vào giao diện |
| `start.sh` | Dựng `vbctl`, mở tmux hai tab `server`, `test` | |
| `ext/manifest.json` | MV3. `key` cố định nên ID luôn là `amhcioodpgpempepjkchdoaodfhaedjg` | Chrome |
| `ext/background.js` | Service worker: định tuyến, kho công thức | Chrome |
| `ext/bridge.js` | Content script, isolated world: đọc mã ghép cặp, chuyển tin | Tab ứng dụng mở |
| `ext/page.js` | Content script, **MAIN world**, `document_start` | Tab ứng dụng mở |
| `crates/core/src/words.rs` | Từ khóa nhận nút gửi thêm cho extension | Trong engine |
| `crates/e2e/` | Kiểm thử cả đường ống trên trang mô phỏng: `cargo e2e` | |
| `test/www/` | Các trang mô phỏng | Chromium |
| `daemon.py`, `voice_bridge.py` | **Dự phòng, để đối chiếu.** Server và máy khách bản đầu tiên | `uv run --script`; `/usr/bin/python3 -IS` |
| `test/run.py`, `test/server.py` | **Dự phòng, để đối chiếu.** Bộ thử bản đầu tiên | `uv run --script` |

### Tên tương ứng giữa hai bản

| Việc | Rust (bản chính) | Python (dự phòng) |
|---|---|---|
| Bản thu, độ to, ngưỡng | `Recording` | `Audio` |
| Nhịp phát | `Pacer`, `Engine::pump` | `Player` (micro ảo), `PagePlayer` (trong trang) |
| Thu micro | `Mic`, `Engine::record`, `take_frames` | `capture()`, `real_mic()` |
| Micro ảo | Không có | `create_mic()`, `ensure_mic()` |
| Lượt nói, lần thử | `Turn`, `Attempt` | `Turn`, `Attempt` |
| Chọn trang | `sources::plan`, `SITES`, `trail_ms` | `plan()`, `PREFER`, `ALIAS`, `TRAIL` |
| Điều khiển một lần thử | `attempt()`, `converse()`, `accept()` | `attempt()` |
| Nghi thiếu chữ | `looks_cut()` | `sparse()` |
| Bỏ dấu chấm cuối | `drop_final_stop()` | `no_dot()` |
| Đưa chữ về một dòng | `single_line()` | Không có |
| Phím thật | `press_key()` | `key()` |
| Nhấn, nhả phím | `Dictation`, `TalkKey` | `press()`, `release()` |
| Dán chữ | `insert()`, `UserDesktop::paste` | `insert()` |

## 2. Âm thanh

Định dạng xuyên suốt: PCM s16 mono 48 kHz, khung **20 ms** (`FRAME_SAMPLES` = 960 mẫu).

```
micro thật ─pw-record─▶ Mic ─▶ Recording ─▶ Pacer.next() ─ tin pcm ─▶ background ─▶ bridge ─▶ page.js play() ─▶ gom khối 60 ms ─▶ track (MediaStreamTrackGenerator) ─▶ trang
                                            ◀─ tin pos: đã xếp lịch tới khung nào, còn đệm bao nhiêu ─
```

### `Recording`: bản thu của một lượt
Giữ **mọi khung** của lượt để phát lại được, kèm độ to từng khung. `loud(i, j)` so độ to với ngưỡng **hiện tại**, nên khi biết rõ nền hơn thì các khung cũ cũng được xét lại.

```
level()  gộp 4 mẫu một (12 kHz) → lọc bỏ dưới 200 Hz (Butterworth bậc 2) → RMS
nền  = p5,  giọng = p95       trên 250 khung gần nhất, tính lại mỗi 5 khung, sau 25 khung đầu
ngưỡng = max(QUIET_FLOOR=40,  min( max(RISE=1,7 × nền, giọng / DEEP=20),  max(giọng / 4, 1,4 × nền) ))
```
- **Lọc dưới 200 Hz** là phần quan trọng nhất: tiếng ù của quạt, bàn, micro nằm hết ở đó và to hơn cả giọng ([04](04-kinh-nghiem.md), mục 4).
- `giọng / 20`: tiếng động trong phòng nhỏ hơn giọng chính 20 lần thì bỏ qua.
- Trần `giọng / 4`: một câu nói liền không bị coi là tiếng ồn. `1,4 × nền`: cả lượt chỉ có tiếng nền thì không bị coi là có lời.

`has_speech()` là đúng khi có từ 4 khung có tiếng. `surely_quiet()` chặt hơn `!loud()`: nói liền một mạch từ đầu thì nền bị đo theo chính giọng nói, nên muốn bỏ khung phải dùng hàm này.

Hai cờ: `stopping` (đã nhả phím và lấy hết phần kẹt trong bộ đệm micro), `closed` (không còn khung mới). `crates/core/tests/golden.rs` so kết quả từng khung với bản Python.

### `Mic`, `take_frames()`: thu
- Linux: `pw-record` với `node.dont-fallback` và `node.dont-reconnect`, để rút micro thì báo lỗi thay vì âm thầm đổi thiết bị. Windows và macOS: `handy-recorder`; Windows 11 đã dùng thật, macOS chưa chạy thử.
- **Thu bằng micro nào** (`mic::choose`): đúng cái người dùng chọn nếu đang cắm, không thì micro mặc định của hệ thống. Không bao giờ là đường thu tiếng loa. Đổi cài đặt thì có tác dụng từ câu sau.
- `file`: giải mã hết rồi phát ra **đúng nhịp thời gian thực**; hết file coi như nhả phím.
- Sau khi nhả phím: bỏ qua 2 khung (còn nằm trong bộ đệm), rồi dừng khi đã im 120 ms (`HANG`) hoặc quá 300 ms (`AFTER_RELEASE`). Dứt lời từ trước khi nhả thì chỉ mất khoảng 60 ms; số thật nằm ở `thu_them`.
- Hủy thì lấy nốt 60 ms còn trong bộ đệm rồi dừng, để hoàn tác không cụt từ cuối.
- Lệnh dừng tới trước lệnh bắt đầu trong vòng 150 ms (`STRAY_STOP`) là một cú chạm quá nhanh: micro không bị bỏ mở.

### `Pacer`: đưa vào trang đúng nhịp
Có khung là gửi ngay, chỉ giữ lại khi trang đã đủ đệm. `pump()` gọi `next()` mỗi 5 ms trong lúc trang đang nghe.

| Cơ chế | Cách làm |
|---|---|
| Đệm trong trang (`want`) | 80–240 ms, lượt đầu 140, trang tự học và lưu ở `recipe.lead`: bằng mức tới muộn nhất đã thấy cộng 70 ms (`leadFor`: 40 ms chờ gom đủ khối, 30 ms dự phòng), tăng ngay, giảm từ từ. Tin đi qua luồng chính của trang, trang bận lâu hơn mức đệm là hụt tiếng |
| Khung đầu | Tiếng đang chờ gửi (`waiting`) cũng là đệm, nên trang chỉ đợi thêm phần còn thiếu, thấp nhất 60 ms |
| Câu đầu tiên sau khi mở trang | `for_fresh_page()`: giữ đệm 240 ms suốt câu, và không tính tiếng đang chờ là đệm (chúng đi thành nhiều tin riêng). Trang vừa mở còn chạy mã khởi động nên hay đứng lâu. Chậm hơn khoảng 0,1 giây, chỉ câu đó |
| Đuổi kịp khi trễ | Đệm trong trang cộng phần chưa gửi quá `want` + 40 ms và đang im thì bỏ khung im lặng; vẫn chừa 6 khung ranh giới câu (3 khung khi trễ quá 12 khung) và 3 khung trước âm kế tiếp |
| Biết đã phát hết | `check()`: trang đã xác nhận xếp lịch khung cuối của `loud_end + HANG`, và khung đó đã phát được ít nhất `tail` khung |
| Tua lại | `rewind()`: trang tự đóng micro thì lùi về chỗ nghỉ gần nhất, tối đa 1 giây |
| Hụt tiếng | Trang hết khung để phát đúng lúc có tiếng thì tăng `gaps`; lúc im thì tính riêng, vô hại |
| Câu đầu vẫn hụt dù đệm đã dày nhất | Trang đứng quá 240 ms, một từ bị đứt thành hai. Phát lại một lần trên chính trang đó (`torn_on_a_fresh_page()`), kết quả có `replayed`. Câu dài từ 10 giây thì không phát lại mà báo `maybeIncomplete`: phát lại lâu đúng bằng độ dài câu. Các câu sau không xét, vì trang thật hụt một chút vẫn nghe đủ chữ |

`tail` = `max(VOICE_BRIDGE_TAIL=2, trail_ms/20 − HANG)`. `trail_ms` hiện chỉ có Gemini, 600 ms.

Trong trang:
- `likeMic()`: track tự tạo phải cư xử như micro thật; trang gọi `applyConstraints` mà bị từ chối là bỏ cuộc.
- Chrome **khóa** `AudioContext` tới khi có thao tác thật, trừ khi trang đang thu micro thật. Nên `warm()` gọi `openReal()`: mở kèm micro mặc định trong suốt lượt, không đưa track đó cho trang, và `run()` đóng nó bằng `closeReal()` ở mọi lối thoát. Máy không có micro thì bỏ qua bước này. Phím F24 trên Hyprland vẫn là đường dự phòng.
- **Ghi thẳng vào track**, không qua `AudioContext`. Trang nghe bằng WebAudio thì sau track còn một bộ đệm của Chromium, và phần lớn quy tắc dưới đây là vì nó. Vì sao có từng quy tắc và từng con số: [11](11-dut-tu-va-bo-dem-chromium.md):
  - `prime()`: trang vừa gọi `createMediaStreamSource` thì gửi một khối im lặng để mở khóa. `untilHearing()` đợi trang đọc được ba nhịp (tối đa 300 ms) rồi mới báo `mic open`. Trang có WebSocket thường đã đọc xong từ trước, nên không chờ thêm.
  - `idle()`: chưa có tiếng nói thì im lặng vẫn chảy đều, như micro thật. Lúc dừng thì đưa im lặng tới ngay (`stopMic()` đưa ba khối, rồi mỗi nhịp một khối), vì Claude phải nhận thêm vài khối mới đóng micro.
  - `flush()`: gom 3 khung thành khối 60 ms, và không ghi trước quá 240 ms (`ROOM`). Trang bị đứng rồi nhận dồn thì phần dư đợi ở `feed.queue`, nhịp sau ghi tiếp. Cỡ khối không đổi giữa chừng được.
  - Hụt tiếng: nạp lại đệm, rồi ghi tiếp phần đang đợi. Không bỏ khung nào. Tiếng đang dồn ngay phía sau cũng là đệm, nên chỉ chèn phần im lặng còn thiếu; biết dồn bao nhiêu nhờ `t`.
- Số đo thêm: `pageBufferMs` (đệm thấp nhất, cao nhất), `targetBufferMs`, `quietGaps` (hụt lúc im lặng, vô hại).

### Bản Python dự phòng: micro ảo
Mặc định phát vào một micro ảo PipeWire thay vì bơm vào trang:

```
micro thật ─pw-record─▶ capture() ─▶ Audio.f[] ─▶ Player.next() ─ống 4 KB─▶ pw-cat ─pw-link─▶ voice-bridge:input_MONO ─▶ Chrome
```

`create_mic()` tạo node `support.null-audio-sink`, `media.class=Audio/Source/Virtual`, `object.linger=true`, `priority.session=1` (thấp, để không giành làm mặc định khi có micro thật). `ensure_mic()` chạy trước mỗi lần thử vì PipeWire có thể khởi động lại.

`Player` phát vào đó. Mỗi lần thử một luồng và một tiến trình `pw-cat`. Ống 4 KB nên lệnh ghi bị chặn đúng theo nhịp phát, không cần đồng hồ riêng. Ghi **im lặng** cho tới khi có cả `open` (trang đang nghe) và `linked` (đã nối dây).

| Cơ chế | Cách làm |
|---|---|
| Đuổi kịp khi trễ | Còn dồn quá 4 khung và đang im thì bỏ khung im lặng; vẫn chừa 60–120 ms ranh giới câu và 60 ms trước âm kế tiếp |
| Chống giật | `CUSHION`=4 khung (80 ms). Cạn đệm thì gom đủ 3 khung rồi mới phát tiếp. Hụt giữa lúc có tiếng thì tăng `gaps` |
| Biết đã phát hết | `check()`: khung `last_loud + 1 + HANG` đã phát được ít nhất `tail` khung |
| Tua lại | `rewind()`: trang tự đóng micro thì lùi về chỗ nghỉ gần nhất, tối đa 1 giây |
| Tắt | `close()` giết `pw-cat` **từ bên ngoài**. Chưa nối dây thì luồng kẹt ở `write()`, không tự thấy cờ `dead` |

`tail` = `max(TAIL=5, TRAIL[host]/20 − HANG)`. `TRAIL` hiện chỉ có Gemini, 600 ms.

Vì vậy phần "xả" sau **âm cuối** khoảng **220 ms** (HANG 120 + TAIL 100) cộng phần tồn đọng. Dứt lời rồi mới nhả phím thì phần lớn khoảng này đã trôi qua, `xa` chỉ còn 50–90 ms.

`VOICE_BRIDGE_INPUT=page` cho bản Python bơm trong trang bằng `PagePlayer`, dùng chung logic với `Player`. Lõi Rust thay nó bằng `Pacer`, vì `PagePlayer` đệm hai lần nên chậm hơn.

## 3. Vòng đời lượt nói

- `Turn`: một lần nhấn phím. Có `recording`, `plan` (danh sách trang sẽ thử), `result`.
- `Attempt`: một lần thử trên một trang. Có `id` duy nhất (khởi từ thời gian, nên không trùng khi server khởi động lại).
- `State.recording` lượt đang thu · `State.attempt` lần thử đang chạy · khóa `page`: chỉ một lần thử tại một thời điểm, lượt sau vẫn được thu trong lúc chờ.
- Engine chạy trên một luồng. Không giữ `borrow` của `state` qua `.await` (clippy chặn).

### Chọn trang: `plan()`
- Có chỉ định trang: `[h, h]`, tức thử lại một lần trên chính nó.
- Không chỉ định: xếp theo (vừa hỏng trong 10 phút, chưa sẵn sàng, thứ tự người dùng xếp, thứ tự `Site::ALL` = Claude, Grok, ChatGPT, Gemini).

### Nguồn đã chọn (`engine/sources.rs`)
Nguồn là bộ ba (trang, trình duyệt, profile) trong tệp cài đặt, cái đầu là nguồn chính. Mỗi trang chỉ dùng một tài khoản.

| Lúc | Engine làm |
|---|---|
| Vừa bật, hoặc vừa đổi nguồn | Đóng cửa sổ của nguồn đã bỏ, mở nguồn còn thiếu, lần lượt từng cái |
| Nhấn phím mà **còn trang dùng được** | Dùng trang đó ngay. Xong câu mới mở lại nguồn đang đóng |
| Nhấn phím mà **chưa trang nào dùng được** (`plan_or_open()` trả `None`) | Thu tiếng ngay, mở trang sau lưng, khung nổi báo `openingPage`. Trang nào dùng được trước thì dùng trang đó |
| Trang hay trình duyệt bị đóng | Không làm gì cho tới lần nói sau: có thể người dùng cố ý tắt |
| Trang nối được mà không có nút đọc chính tả | `noDictation`. Lệnh `showSource` đưa cửa sổ ra để đăng nhập, xong thì tự ẩn |
| Mở được mà không ai nối về sau 20 giây | `noExtension`: trình duyệt đó chưa cài extension |
| Extension nối tới mà chưa có trang nào | Nó vừa được cài, hoặc trình duyệt vừa bật. Sau 4 giây trang vẫn chưa nối thì mở lại trang, vì extension không vào được trang đã mở từ trước |

- Đợi trang tối đa 20 giây. Trang mở từ trước mà không dùng được thì chỉ đợi 4 giây: nó đang cần người dùng, không phải đang tải. Hết giờ thì báo lỗi, câu nói vẫn còn để thử lại.
- Profile hay trình duyệt đã chọn không còn trên máy thì bỏ qua nguồn đó: mở một profile lạ là trình duyệt tạo ra profile trống.
- Trong ứng dụng desktop, chưa qua màn hình đầu (`agreedTo` trong cài đặt) thì **không mở micro**, trả `NOT_SET_UP`. `vbctl serve` không hỏi, vì nó không có màn hình nào.

### `drive()`: thử lần lượt
Chuyển sang trang kế tiếp khi lỗi. Dừng sớm khi: đã hủy; **hai** trang trả trống (coi như không có lời nào). Còn giữ `t.best` (bản bị nghi thiếu) thì trả bản đó kèm `maybeIncomplete`.

### `converse()`: vòng lặp điều khiển, mỗi 25 ms hoặc khi có tin
Tính lại **trạng thái mong muốn** từ đầu ở mỗi vòng rồi gửi `tick`:

| `want` | Khi nào |
|---|---|
| `cancel` | Đã hủy, hoặc hết thu mà không có tiếng nói |
| `more` | Trang tự đóng micro và còn tiếng chưa phát |
| `end` | Đã phát hết (`drained`), hoặc trang tự đóng và không còn gì để phát |
| `run` | Còn lại |

Thứ tự xét tin quan trọng: xét `reply` **trước** `clean`, vì hai tin có thể về cùng lúc.

### Nghi thiếu chữ: `looks_cut()`
Có từ 2,5 giây tiếng trở lên mà dưới **8 ký tự/giây** (chữ Hán, Nhật, Hàn nhân 2,5). Nếu trang kế tiếp khác trang này và lượt dưới 20 giây thì phát lại sang đó, sau cùng lấy bản dài hơn. Số đo thật: lượt cụt 2,5–6, lượt đủ từ 12.

### Phím thật: `press_key()`
Gửi phím tới **đúng cửa sổ** qua `hyprctl dispatch hl.dsp.send_shortcut`, không đổi focus của người dùng. `F24` để mở khóa âm thanh, `space` để nhấn nút đang focus.

## 4. Giao thức

### Máy khách ↔ server: Unix socket, một dòng JSON mỗi chiều
Gửi `{"op", "site"?, "file"?}`. `op`: `status start stop cancel retry last file trace learn inspect forget key`, và `talk` (dưới đây). Trả `{"type": "ok|result|learned|status|error", ...}`. `stop` chỉ trả lời khi đã có chữ.

Mẫu trả lời của `status`: `tests/contract/status.json`. Khóa trong kết quả một lượt và số đo: [05](05-so-do-do-tre.md), mục 1. Mọi khóa là tiếng Anh, camelCase; bản Python dự phòng còn dùng tên cũ nên **không gọi chéo được nữa** (mẫu của nó: `daemon-status.json`, chỉ `test/run.py` dùng).

**Lỗi** có dạng `{"type": "error", "code", "error"}`. `code` là một mã trong `crates/core/src/error_code.rs`, giao diện chọn câu theo mã; `error` là chi tiết bằng tiếng Việt cho nhật ký và dòng lệnh. Không rẽ nhánh theo `error`. Mã do extension gửi chỉ được nhận nếu nói về trang, còn lại thành `PAGE_FAILED`.

**`talk`** là phím và nút: `{"op": "talk", "action": "press|release|cancel|finish|toggle|again"}`. Engine nhận rồi trả lời ngay; việc xảy ra sau đó xem ở `watch`. Khung nổi, khay, `vbctl press` và phím thật đều đi đường này. `start` và `stop` là đường thấp hơn, để đo và chẩn đoán: chúng không dán chữ.

**Lịch sử:**
- `{"op": "history", "before"?}` trả một trang, mới nhất trước, tối đa 50 câu và 500 KB; `before` là câu cuối của trang trước. Mẫu: `tests/contract/history-page.json`.
- `{"op": "retryEntry", "entry", "site"?}` nhận dạng lại một câu, trả lời khi đã có kết quả. Chữ mới vào lịch sử, **không dán đi đâu**.
- Lỗi riêng: `HISTORY_UNAVAILABLE` (không mở được, hoặc đang tắt), `RECORDING_GONE` (bản thu đã quá hạn).

**`applySettings`**: tệp cài đặt vừa đổi, engine đọc lại và dùng ngay. Lệnh không mang theo giá trị nào, nên engine trong ứng dụng hay `vbctl serve` đều thấy như nhau.
- Đổi phím nói: đang giữ phím cũ thì dừng câu đó và vẫn lấy chữ, trả phím cũ cho hệ thống, rồi mới nghe phím mới. Tin tới muộn từ phím cũ bị bỏ.
- Đổi thời hạn lịch sử: dọn ngay theo hạn mới. Chọn `nothing` là xóa hết, kể cả câu đang nói (câu đó vẫn ra chữ).

**`unblockMicrophone`** `{"op": "unblockMicrophone", "site"}` (`vbctl unblock`, nút "Cho phép micro") mở lại micro của trang mà người dùng đã chặn trong trình duyệt. Chỉ gửi khi người dùng bấm. Trang chưa báo có quyền sau 3 giây thì trả `PAGE_MICROPHONE_BLOCKED`: trình duyệt không cho, ví dụ do quy định của tổ chức.

**`showSource`** `{"op": "showSource", "site"}` đưa cửa sổ của một nguồn đã chọn ra trước mặt người dùng. Trang dùng được rồi thì lệnh này không làm gì. Đây là chỗ **duy nhất** cửa sổ chat được hiện ra, và chỉ khi người dùng bấm.

**`watch`** giữ kết nối và gửi trạng thái cho giao diện, mỗi lần đổi một dòng JSON. Mẫu đủ các trường: `tests/contract/engine-state.json`.
- Mỗi dòng là **cả trạng thái**, không phải phần thay đổi. Bên nhận chậm thì bỏ qua các bản cũ, không làm chậm lượt nói.
- Đang thu thì gửi mỗi 50 ms, kèm thời gian và độ to giọng (0 tới 1, tiếng ồn nền là 0).
- Không có nội dung nói, chỉ có số ký tự. Chữ chỉ đi qua lệnh `history`, và trong ứng dụng chỉ cửa sổ chính được gọi lệnh đó.
- `recording` và `processing` có thể cùng lúc: nói câu sau khi câu trước chưa xong.
- `overlay` là thứ khung nổi phải hiện: `hidden`, `listening`, `processing`, `openingPage`, `cancelled`, `interrupted`, `failed`, `notice`. Engine quyết cả việc bao giờ hết hiện; giao diện chỉ vẽ.
- `sources`: nguồn đã chọn theo thứ tự người dùng xếp, rồi tới trang khác đang mở. `status`: `closed`, `opening`, `noExtension`, `ready`, `needsSignIn`, `noDictation`, `failing`. `needsSignIn` là chưa đăng nhập: trang đăng nhập, nút đăng nhập, hoặc hộp chặn đòi đăng nhập (QD-17). Mọi nguồn đều `needsSignIn` thì nhấn phím nhận ngay `SIGN_IN_NEEDED`, không mở micro; `noDictation` là đã vào được trang mà không thấy nút đọc chính tả.
- `talkKey` cho biết phím nói dùng được chưa, và ai đang giữ nó (`taken`). `null`: engine này không nghe phím.
- `history` cho biết đang giữ bao lâu (`keep`), có ghi được không (`failing`), và danh sách đã đổi chưa (`revision` khác trước thì đọc lại).

### Ứng dụng desktop: engine nằm bên trong
`EngineHost` (`crates/engine/src/host.rs`) chạy engine trên một thread riêng của ứng dụng.
- **Đã có engine khác** (`vbctl serve`) thì ứng dụng dùng cái đó, mỗi giây thử lại một lần, và thay chỗ khi cái đó tắt. Hai bên phân biệt nhau bằng tệp khóa cạnh socket (Windows: named pipe).
- **Trạng thái luôn đọc qua socket** bằng `watch`, nên engine riêng hay `vbctl serve` đều cho kết quả như nhau.
- Engine nào cũng tự mở các nguồn trong cài đặt. **Engine riêng của ứng dụng** còn đóng các cửa sổ chat khi ứng dụng thoát; engine của người khác thì để yên.

Giao diện nhận `EngineView`, một trong ba dạng: `starting`, `running {state}`, `stopped {code}`. Mẫu: `tests/contract/engine-view.json`. Lệnh `engine_view` cho giá trị lúc này, sự kiện `engine-view` cho mỗi lần đổi. `tests/contract/error-codes.json` là danh sách mọi mã lỗi, để giao diện không thiếu câu nào.

**Cài đặt** (`src-tauri/src/preferences.rs`): lệnh `preferences` đọc, `change_preferences {kind, value}` đổi **một mục**, sự kiện `preferences` và `interface-language` báo giá trị mới. Trình tự: kiểm giá trị, ghi tệp, báo giao diện và khay, rồi `applySettings`. Giao diện luôn hiện giá trị Rust báo lại, nên ghi hỏng thì ô tự về như cũ. "Khởi động cùng máy" hỏi thẳng hệ điều hành, không chép vào tệp. Engine chưa chạy thì nó tự đọc tệp lúc bật. Màn hình đầu gửi `setUp`, vừa ghi nguồn vừa ghi là đã đồng ý. Lệnh `browser_choices` liệt kê trình duyệt và profile, `microphones` liệt kê micro đang cắm. Đổi micro thì giao diện chỉ gửi ID, và Rust chỉ nhận ID nó vừa thấy, vì ID đi vào dòng lệnh `pw-record`. `show_source` là `showSource` ở trên.

### Server ↔ extension: WebSocket
Mỗi profile Chrome có extension là **một kết nối riêng**. `State.owner[host]` cho biết kết nối nào giữ tab đó; lệnh chỉ gửi tới kết nối ấy.

**Ghép cặp (protocol 2).** Mỗi cửa sổ chat có một mã ngẫu nhiên 128 bit, để engine biết đúng là cửa sổ nó đã mở, không phải cùng trang ở profile khác, cũng không phải chương trình khác giả làm extension:
1. `ChatPages` sinh mã, ghi vào tệp `.pages`, rồi mở trang với `#voice-bridge=<mã>`. Ghi trước khi mở, vì trang có thể nối về trước cả lúc cửa sổ hiện.
2. `bridge.js` đọc mã, xóa nó khỏi địa chỉ, giữ trong `sessionStorage`, và gửi lại trong `tabs`.
3. Engine chỉ nhận trang có mã khớp (`admits()`). Trang lạ thì bỏ qua và ghi một dòng nhật ký. Từ đó chỉ nghe đúng kết nối đang giữ trang, và chỉ gửi tới đúng mã đó.
4. Trang có thể xóa sạch `sessionStorage` (Claude làm vậy khi hết đăng nhập). `background.js` nhớ tab nào là của ứng dụng trong `storage.session`, nên trao lại mã khi tab tải xong mà không nối về.

Cái này **không** chặn được người dùng khác trên cùng máy: họ đọc được dòng lệnh của trình duyệt, trong đó có địa chỉ mở trang.

| Chiều | Tin | Ý nghĩa |
|---|---|---|
| → | `words {words}` | Từ khóa nhận nút, gửi ngay khi nối. Tên: `dictate`, `stop`, `done`, `cancel`, `send`, `voiceChat` |
| → | `begin {id, host, input, learn, trace}` | Bắt đầu. `input`: `page` là bơm trong trang. `background.js` gắn thêm `recipe` |
| → | `tick {id, host, want, next}` | Trạng thái mong muốn. `next`: có lượt khác đang chờ, dọn nhanh |
| → | `pcm {id, host, n, first, waiting, t, d}` | Một khung âm thanh, chỉ khi `input=page`. `waiting`: còn bao nhiêu ms chờ gửi ngay sau. `t`: đồng hồ của lượt lúc gửi, để trang biết khung này tới muộn bao nhiêu. Bản Python không gửi hai trường này |
| → | `inspect`, `forget`, `focus` | Chẩn đoán |
| → | `probe`, `refresh` | Xem lại tình trạng trang; tải lại trang đã mở quá lâu |
| → | `ping` mỗi 15 giây, `reload` | Giữ service worker thức; nạp mã mới |
| → | `allowMicrophone {host, tab, byUser}` | Trang đã khớp mã báo `mic` là `prompt` hoặc `denied`: tiện ích đặt quyền micro thành cho phép (`chrome.contentSettings`, chỉ khi đang là "ask") rồi hỏi lại trang. `denied` mà cài đặt vẫn là "ask" nghĩa là Chrome tự chặn, không phải người dùng. Người dùng đã chặn thì chỉ mở khi có `byUser`. Không dựa vào đuôi `#voice-bridge` vì ai cũng gõ được |
| → | `microphoneSites {hosts}` | Các trang đang dùng, chỉ gửi cho kết nối đang giữ một trang. Trang đã cấp mà không còn trong danh sách thì tiện ích trả lại "ask" |
| ← | `tabs {tabs: [{host, token}], hosts, version, protocol, consent}` | Danh sách tab. `hosts` chỉ để bản Python dùng. Engine chỉ đòi khớp `protocol`, không đòi trùng `version`. Lệch thì từ chối lượt nói và nói rõ bên nào phải cập nhật. `consent: false`: cài từ Store mà người dùng chưa đồng ý, engine cũng từ chối |
| ← | `info {host, ready, start, signIn, mic, active, visible}` | Tình trạng trang. `signIn`: chưa đăng nhập (trang đăng nhập, nút mang đúng nhãn đăng nhập, hoặc hộp chặn đòi đăng nhập), khi đó không báo `start`. Trang chưa dùng được mà có lời mời đăng nhập viết kiểu khác cũng bật. Lượt tới trang chưa đăng nhập báo `SIGN_IN_NEEDED`, không bấm nút, không tải lại trang |
| ← | `mic {id, open}` | Trang bắt đầu nghe, hoặc tự đóng giữa lượt |
| ← | `result {id, text, ms, api, uses}` / `error {id, code, error, retry}` | Kết quả |
| ← | `late {id, text}` | Trang ra thêm chữ sau khi đã trả |
| ← | `clean {id, clean, reload}` | Trang đã về trạng thái nghỉ; `reload`: sắp tự tải lại. Trang cũ còn báo dùng được cho tới lúc mất hẳn, nên lượt nào vào trúng nó thì được thử lại một lần trên trang mới |
| ← | `pos {id, i, n, gaps, lead, want}` | Trang đã phát tới đâu, chỉ khi `input=page` |
| ← | `need {id, key}` | Xin một phím thật |
| ← | `draft`, `gone`, `state`, `trace`, `learned` | Sao lưu nháp, mất tab, nhật ký |

Tin nào nói về một trang cũng kèm `tab`, là mã ghép cặp của cửa sổ đó, ở cả hai chiều.

Trong tab, `bridge.js` và `page.js` trao đổi bằng `postMessage({voiceBridge: 'in'|'out', m})`.

## 5. Trong trang (`ext/page.js`)

Không có dòng nào riêng cho từng trang. Thoát ngay nếu tab không có `#voice-bridge` hoặc `sessionStorage.voiceBridge`, tức là không do ứng dụng mở.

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

Bộ từ nhận nhãn có hai lớp:
- **Có sẵn trong extension:** `DICT`, `VOICE`, `DONE`, `STOPS` (Việt, Anh, một phần Trung); `CANCELS` và `SENDS` là chốt chặn nên có thêm chín ngôn ngữ nữa.
- **Ứng dụng gửi thêm** (`crates/core/src/words.rs`): trang đổi nhãn nút thì chỉ cần bản ứng dụng mới, không phải đợi Store duyệt. Chỉ là chữ, so nguyên văn, tối đa 60 từ mỗi loại, từ quá ngắn thì bỏ.

**Từ sai chỉ được làm mất nút, không được làm bấm nhầm.** Từ thêm để bấm (`dictate`, `stop`, `done`) không bao giờ thắng `SENDS` và `CANCELS` có sẵn; từ thêm để tránh (`cancel`, `send`, `voiceChat`) chỉ làm chặt hơn. Thử nhãn mới trên trang thật mà không dựng lại: `VOICE_BRIDGE_WORDS`. Vẫn không được thì dùng `learn`.

`asksToSignIn()`: đang ở địa chỉ đăng nhập, hoặc có nút đăng nhập. Chỉ xét khi trang chưa dùng được, và báo sớm sau 4 giây.

### Micro
`getUserMedia` của tab trả về track do `pageMic()` tạo, `play()` xếp lịch từng khung vào đó. Với bản Python dự phòng (`input` khác `page`), nó được đổi sang thiết bị tên `voice-bridge` (`deviceId: exact`), tắt khử vọng và lọc ồn. Gọi ngoài lượt thì track bị dừng ngay. Các hook khác chỉ để **quan sát**:

| Hook | Để biết |
|---|---|
| `MediaStreamTrack.stop/clone`, `MediaRecorder.stop` | Micro đã đóng chưa (`live()`) |
| `MediaRecorder.start`, `WebSocket.send` (gói lớn), `RTCPeerConnection` nối xong | Trang **thật sự nghe** (`ready`) |
| Tin về trên WebSocket đang chở âm thanh | Máy chủ báo hết chữ chưa (`shapes`, `endAt`). Chỉ xem **hình dạng** tin: tên trường, loại tin, đúng/sai |
| `AudioContext.createMediaStreamSource` | `AudioContext` có bị khóa không; trang bắt đầu đọc track từ lúc nào (`pulled`) |
| `SpeechRecognition.start` | Truyền track của ta vào Web Speech |

### Các bước của một lượt: `doJob()`
1. `startMic()`: tìm ô nhập → dọn → tìm nút → `press()` (chuỗi `pointerdown` … `click`). Trang không xin micro trong 1,5 giây thì thử `pressReal()` (phím cách thật); không được thì bấm lại một lần.
2. `untilHearing()`: mở khóa `AudioContext` nếu cần, đợi `ready`. Trang không cho dấu hiệu thì ghi `silentReady` để lần sau chỉ đợi 120 ms. Trang nghe bằng WebAudio thì đợi thêm `pulled`.
3. Báo `mic open`, chờ `want=end` hoặc micro tự đóng.
4. Tự đóng giữa lượt: thu phần chữ đã có vào `parts`, chờ `more` rồi quay lại bước 1. Các đoạn được nối bằng dấu cách. Ba lần liền tự đóng mà không ra chữ thì báo lỗi để chuyển trang.
5. `stopMic()`: bấm dừng. Micro không đóng sau 1,2 giây thì thử phím thật, sau 2,5 giây nữa thì đóng hộ.
6. `harvest()`: chờ chữ xong (bên dưới) → `result`.
7. Theo dõi thêm 900 ms → `late` nếu có, `recipe` mới.
8. `run()` luôn dọn: đóng track, xóa ô nhập, báo `clean`. Câu đã hủy thì đợi thêm 400 ms xem trang còn trả nốt chữ không, và trông thêm 10 giây sau đó (`sweep()`). Chữ hiện ra trong lúc này là của câu đã hủy nên không gửi đi lưu (`dropped`), trừ khi người dùng vừa thật sự gõ hay bấm vào trang. Kẹt thì tải lại trang, tối đa một lần mỗi 20 giây.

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
- Khóa của mỗi tab là mã ghép cặp, nên cùng một trang mở ở hai cửa sổ không lẫn nhau. Tin có mã mà không thấy tab đó thì thôi, không gửi sang cửa sổ khác. Bản Python chỉ gửi tên miền: lấy tab nối sau cùng.
- **Tự nạp mã mới**: server so `version` với `ext/manifest.json`; khác thì gửi `reload` → `chrome.runtime.reload()` → `bridge.js` thấy ngữ cảnh mất, đợi 2,5 giây rồi tải lại tab. Cần Developer mode bật.

## 7. Máy khách và Hyprland

Lệnh ở `dictation.rs` và `chat_pages.rs` trong `crates/engine/src/`, phần Hyprland ở `desktop/hyprland/`.

- Mở trang: chỉ nhận bốn trang đã biết, và trang thử `http://<tên>.localhost:<cổng>/`. Mở cửa sổ kiểu ứng dụng `--app=URL#voice-bridge` (không dùng cửa sổ thường, xem [04](04-kinh-nghiem.md), mục Chrome). Lưu địa chỉ cửa sổ để ẩn, hiện, đóng và gửi phím.
- **Mở ngầm:** ngay trước khi mở, đặt một `hl.window_rule` có tên, chỉ khớp cửa sổ của đúng trang đó, đưa nó thẳng vào `special:voice-bridge` và `no_initial_focus`. Cửa sổ vừa hiện thì tắt quy tắc, để không giấu nhầm cửa sổ người dùng tự mở. Nhờ vậy mở trang giữa lúc đang gõ mà ô đó không mất focus lúc nào.
- **Nhận cửa sổ:** trình duyệt đặt tên cửa sổ ứng dụng là `<trình duyệt>-<tên miền>__<đường dẫn>-<profile>`, ví dụ `chrome-claude.ai__new-Default`, `brave-grok.com__-Default` (Chromium cũng dùng chữ `chrome`). Trước khi gửi phím, ẩn hay đóng đều kiểm lại đó còn là cửa sổ trình duyệt, vì Hyprland dùng lại địa chỉ của cửa sổ đã đóng.
- Trình duyệt chạy trong nhóm tiến trình riêng: `Ctrl+C` ở engine không kéo theo trình duyệt của người dùng.
- **Windows, macOS** (`desktop/portable/chat_windows.rs`, phần chạm hệ thống ở `crates/native/src/windows_chat.rs`, `macos_chat.rs`): xem danh sách cửa sổ trước và sau khi mở, cửa sổ mới có đúng địa chỉ là của ta. Trả con trỏ về chỗ cũ, ẩn, rồi một luồng riêng canh thêm 8 giây vì trình duyệt vừa khởi động còn tự hiện lại nó; người dùng bấm xem trang thì thôi canh ngay. Windows đưa ra ngoài màn hình và bỏ khỏi taskbar. macOS dời ra góc màn hình trước rồi mới thu nhỏ, vì thu nhỏ phải đợi Dock. Trình duyệt đang bận thì bỏ qua lệnh, nên lệnh ẩn được nhắc lại tới khi nó nghe, tối đa 90 giây; cửa sổ nào đã có từ trước và người dùng còn thấy cửa sổ không thì hỏi hệ thống, không hỏi trình duyệt. Mã cửa sổ kèm tên ứng dụng (Windows) hoặc số tiến trình (macOS), nên không nhầm với cửa sổ khác dùng lại số cũ. Không gửi phím thật vào cửa sổ ẩn. Vì sao: [04](04-kinh-nghiem.md), mục "Cửa sổ chat trên Windows và macOS".
- Gemini (`NEEDS_FRAMES`) phải được vẽ dù đang ẩn. Hyprland: tạo output headless `VOICE-BRIDGE` 1280x800@15 ở tọa độ −20000, chuyển cửa sổ sang đó. Windows: đặt trên cùng, chỉ ló 4 px ở góc trên bên trái của màn hình ngoài cùng bên trái, nằm trong viền trong suốt của cửa sổ nên không thấy gì. macOS: dời ra góc, không thu nhỏ.
### Phím nói (`talk_key.rs`, `dictation.rs`, `desktop/hyprland/keys.rs`)
Mọi thứ vào **một hàng đợi**, mỗi thứ mang giờ nó thật sự xảy ra: phím, nút trên khung nổi, `vbctl`, khóa màn hình, máy ngủ. `TalkKey` là máy trạng thái thuần, không có đồng hồ:

| Trạng thái | Ra khỏi khi |
|---|---|
| `Idle` | Nhấn: bắt đầu thu ngay |
| `Down` | Nhả |
| `LettingGo` | Sau 50 ms: giữ từ 300 ms thì dừng, tính từ lúc nhả; ngắn hơn thì là một lần chạm. Nhấn lại trong 50 ms là phím rung |
| `BetweenTaps` | Chạm nữa trong 500 ms: nói rảnh tay (hoặc giữ thì vẫn là giữ để nói). Hết giờ: bỏ |
| `HandsFree` | Nhấn: dừng |

- Hủy, xong, mất nguồn phím, khóa màn hình, máy ngủ: ra khỏi mọi trạng thái. Riêng hai cái cuối vẫn lấy chữ, nhưng để ở clipboard.
- Nhả tới trước nhấn trong 150 ms (hai tiến trình `vbctl`) là một lần chạm. Hệ điều hành báo nhấn lặp lại khi giữ thì bỏ qua.
- Trên Hyprland: gán lúc chạy, gán lại khi cấu hình nạp lại, không giành phím đã có chủ. `Esc` chỉ bị giữ khi đang nghe. Đo và thử: [04](04-kinh-nghiem.md), mục "Phím trên Hyprland".
- Đang nghe thì mỗi 0,5 giây xem màn hình có khóa, và đồng hồ có nhảy (máy vừa ngủ dậy) không. Trên Linux còn xin logind hoãn ngủ tối đa 4 giây khi có câu chưa xong.

### Dán chữ (`insert()`, `desktop/hyprland/clipboard.rs`)
1. Lúc ngừng nghe: nhớ cửa sổ đang dùng, và chép trước **mọi** định dạng đang có trên clipboard, tối đa 64 MB mỗi định dạng.
2. Có chữ: màn hình khóa hoặc cửa sổ đã đổi thì chỉ để chữ ở clipboard, và báo.
3. Còn đúng cửa sổ: engine tự làm chủ clipboard, đợi 20 ms cho trình lịch sử đọc xong, gửi `o.universal_paste` của Omarchy (tự chọn phím dán cho terminal), không có thì `Ctrl+V`.
4. Đã có hai lần đọc: đợi thêm 200 ms rồi trả nội dung cũ. Mới một lần: đợi 2 giây, vì có thể chỉ là dò. Không ai đọc trong 2 giây: chữ ở lại clipboard, và báo.
5. Người dùng chép thứ khác trong lúc đó thì thôi, không ghi đè. Ứng dụng tắt thì nhờ `wl-copy` giữ tiếp nội dung cũ, một định dạng.

- Thêm một dấu cách sau mỗi lượt (`VOICE_BRIDGE_SUFFIX`). Dấu chấm cuối lượt đã được server bỏ từ trước (`drop_final_stop()`, giữ `?`, `!`, `...`, `v.v.`).

### Lịch sử (`history/`, `engine/memory.rs`)

```
capture() ─ mỗi khung 20 ms ─▶ hàng đợi ─▶ thread "history" ─▶ audio/<mã>.pcm
remember() ─ chữ hoặc mã lỗi ─▶    〃    ─▶        〃         ─▶ history.db
```

- **Đĩa không bao giờ làm chậm lượt nói.** Mọi việc chạm đĩa nằm trên một thread riêng, làm theo đúng thứ tự gửi. Đĩa đầy, không có quyền, tệp hỏng: lượt nói vẫn ra chữ, khung nổi báo "Câu này không được lưu", câu sau tự thử lại.
- **Mỗi câu một dòng**, dù thử lại bao nhiêu lần. Thử lại hỏng thì giữ chữ cũ. Câu đã hủy, chạm nhầm, im lặng: không giữ gì; hoàn tác thì ghi lại từ bộ nhớ thành câu mới.
- **Chỉ giữ câu nói bằng micro.** `file`, `learn`, `trace` không vào lịch sử.

| `kind` | Là gì | Rời trạng thái này khi |
|---|---|---|
| `recording` | Đang nói hoặc đang chờ chữ. Không hiện trong danh sách | Có kết quả. Engine mở lại mà còn thấy: nghe được thì thành `interrupted`, không thì xóa |
| `interrupted` | Lần trước tắt giữa chừng | Thử lại |
| `failed` | Có tiếng, chưa có chữ, kèm mã lỗi | Thử lại |
| `spoken` | Có chữ | |
| `draft` | Chữ có sẵn trong ô nhập của trang chat, giữ lại trước khi dọn ô đó | |

**Khôi phục:** engine mở lại mà có câu `interrupted` thì đợi trang chat sẵn sàng và người dùng không nói gì, rồi khung nổi hỏi trong 20 giây. Đồng ý thì chữ nằm ở **clipboard**, không dán: lúc này người dùng có thể đang ở cửa sổ khác hẳn. Chỉ hỏi một lần; sau đó câu vẫn nằm trong lịch sử.

**Quá hạn:** dọn lúc mở engine rồi mỗi giờ.

| Thứ | Hạn |
|---|---|
| Chữ, bản nháp | Theo `keepHistory`, mặc định 14 ngày |
| Âm thanh, và câu chưa có chữ | 1 ngày |
| Bản sao lưu trước khi nâng cấp | 1 ngày |
| Tệp hỏng đã để riêng; `drafts.txt` của bản cũ | Như chữ |

- **Xóa là mất trên đĩa:** `secure_delete` ghi đè phần đã xóa trong tệp SQLite. Ổ SSD và hệ tệp có snapshot vẫn có thể còn bản cũ ở tầng dưới, ta không kiểm soát được.
- **Nâng cấp cấu trúc** (`UPGRADES`, số ở `user_version`): sao lưu, rồi mọi bước trong một transaction. Hỏng giữa chừng thì dữ liệu cũ còn nguyên. Dữ liệu của bản mới hơn thì không đụng tới. Bước đã phát hành không được sửa.
- **Tệp hỏng** đổi tên thành `history.broken-<giờ>.db`, rồi bắt đầu kho mới.
- **Chọn không lưu** (`nothing`): xóa cả thư mục lúc mở engine, sau đó không ghi gì, kể cả tạm.
- Âm thanh là PCM thô, khoảng 5,8 MB mỗi phút nói, ép xuống đĩa mỗi 2 giây. Ứng dụng bị giết thì gần như không mất gì; mất điện thì mất tối đa 2 giây cuối.

## 8. Bảng thời hạn

| Ở đâu | Việc | Hạn |
|---|---|---|
| Server | Vòng lặp điều khiển | 25 ms |
| | Chờ tab: bình thường / vừa mất kết nối hoặc lần thử sau | 0,5 / 12 giây |
| | Trang không mở được micro | 15 giây |
| | Từ `end` tới có kết quả | 35 giây |
| | Đã có kết quả, chờ trang dọn | 12 giây |
| | Lỗi, chờ trang dọn trước khi thử tiếp | 6 giây |
| | Một lượt dài nhất | 10 phút, đếm ngược trong phút cuối |
| Phím | Chạm: giữ dưới / lần hai trong | 300 / 500 ms |
| | Đợi sau khi nhả; nhấn lại sát hơn là rung | 50; 30 ms |
| | Lời nhắn trên khung nổi: nhắc giữ phím / đã hủy, đã chép, không lưu được / lỗi / hỏi khôi phục | 3 / 5 / 8 / 20 giây |
| Trang chat | Tải lại khi đã mở quá / không ai nói trong | 12 giờ / 10 phút. Xem lại mỗi 5 phút, mỗi lần một trang |
| Trang | Tìm ô nhập / nút bắt đầu / nút dừng | 5 / 3 / 1,5 giây |
| | Trang phải xin micro sau khi bấm; micro phải mở | 1,5; 6 giây |
| | Đợi trang thật sự nghe: thường / WebRTC / đã biết là không có dấu hiệu | 700 / 3000 / 120 ms |
| | Chờ chữ tối đa | 30 giây |
| | Mất nhịp server thì tự hủy | 5 giây |

## 9. Dữ liệu trên đĩa và biến môi trường

| Đường dẫn | Nội dung |
|---|---|
| `$XDG_RUNTIME_DIR/voice-bridge.sock` | Socket lệnh. Thiếu biến này thì dùng `/run/user/<uid>` |
| `….sock.lock` / `.pages` / `.nid` | Khóa một phiên bản / cửa sổ chat đang mở và mã ghép cặp, tệp 0600 (Windows: `chat-pages.json` cạnh tệp số đo) / ID thông báo |
| `~/.config/voice-bridge/settings.json` | Cài đặt: `language` (`system`, `vi`, `en`), `talkKey` (mặc định `F9`, ví dụ `Ctrl+Alt+Space`), `microphone` (`{id, name}`, `null` là theo hệ thống; `id` trên Linux là tên nguồn trong `pactl list sources`), `overlayPosition` (`bottom` là mặc định, `top`), `keepHistory` (`nothing`, `oneDay`, `fourteenDays` là mặc định, `forever`), `checkForUpdates` (mặc định `true`) |
| `~/.local/state/voice-bridge/turns.jsonl` | Số đo từng lượt, **không có nội dung nói** |
| `~/.local/state/voice-bridge/hints-shown` | Đã nhắc "giữ phím để nói" mấy lần; đủ ba thì thôi hẳn. Xóa tệp là nhắc lại từ đầu |
| `~/.local/state/voice-bridge/newest-version` | Tên bản mới nhất đã thấy trên GitHub. Giờ sửa tệp là lần hỏi gần nhất, nên mở lại ứng dụng nhiều lần vẫn chỉ hỏi một lần mỗi ngày |
| `~/.local/state/voice-bridge/logs/` | Nhật ký của ứng dụng desktop, tối đa 4 tệp, mỗi tệp 1 MB. **Không có nội dung nói.** `vbctl serve` in ra màn hình, không ghi tệp |
| `~/.local/state/voice-bridge/history/` | **Nơi duy nhất có nội dung nói**, xem mục 7. `history.db` là chữ, `audio/<mã>.pcm` là âm thanh. Thư mục 0700, tệp 0600; Windows dựa vào thư mục riêng của tài khoản. Không mã hóa |
| `~/.config/hypr/bindings.lua` | Quy tắc màn hình ảo; phím `F9` nếu không để ứng dụng tự gán. **Nằm ngoài dự án**, cài theo tài liệu 03 |

Đường dẫn trên là của Linux, theo `XDG_CONFIG_HOME` và `XDG_STATE_HOME`. Windows: `%APPDATA%\voice-bridge` và `%LOCALAPPDATA%\voice-bridge`; macOS: `~/Library/Application Support/voice-bridge`.

- **Dữ liệu cũ** ở `~/.local/state/voice-bridge` được chuyển sang một lần, lúc engine mới chạy lần đầu. Chỗ mới đã có tệp thì không đụng tới. Bản Python vẫn ghi ở chỗ cũ.
- **Tệp cài đặt hỏng** được đổi tên thành `settings.broken-<giờ>.json` rồi dùng mặc định. Khóa mà bản này không biết thì giữ nguyên khi ghi lại.
- **Khởi động cùng máy** không nằm trong tệp cài đặt: hệ điều hành giữ, vì người dùng tắt được nó ở ngoài ứng dụng.

| Biến | Tác dụng |
|---|---|
| `VOICE_BRIDGE_PROFILE`, `VOICE_BRIDGE_BROWSER`, `VOICE_BRIDGE_VISIBLE` | Profile Chrome, lệnh trình duyệt, không ẩn cửa sổ |
| `VOICE_BRIDGE_SUFFIX` | Ký tự thêm sau mỗi lượt |
| `VOICE_BRIDGE_EXT` | Thư mục extension khi nạp tay: mã trên đĩa đổi thì engine bảo Chrome nạp lại. `start.sh` đặt sẵn |
| `VOICE_BRIDGE_PORT`, `VOICE_BRIDGE_SOCK`, `VOICE_BRIDGE_STATS` | Dùng cho kiểm thử. Lịch sử luôn nằm cạnh tệp số đo, nên đổi `VOICE_BRIDGE_STATS` là đổi cả hai. Đổi cổng phải sửa cả `background.js` |
| `VOICE_BRIDGE_INPUT` | Chỉ bản Python: `pipewire` (mặc định) hoặc `page` (mục 2) |
| `VOICE_BRIDGE_TAIL`, `VOICE_BRIDGE_TRAIL` | Dò thông số im lặng cuối |
| `VOICE_BRIDGE_SITES` | Thay cho nguồn trong cài đặt: tên trang, cách nhau bằng dấu cách, mở bằng `VOICE_BRIDGE_BROWSER` và `VOICE_BRIDGE_PROFILE`. Để rỗng là không tự mở trang nào |
| `VOICE_BRIDGE_WORDS` | JSON thay cho danh sách từ khóa trong ứng dụng, ví dụ `{"dictate":["diktat"]}`. Để thử nhãn mới trên trang thật |
| `VOICE_BRIDGE_TALK_KEY` | Thay cho `talkKey` trong cài đặt. Để rỗng là không nghe phím nào; bài thử luôn đặt, để không giành phím của máy thật |
| `VOICE_BRIDGE_UPDATES` | Địa chỉ để hỏi bản mới. Để rỗng là không hỏi; bài thử luôn đặt vậy |
| `VOICE_BRIDGE_SETTINGS`, `VOICE_BRIDGE_LOGS` | Đổi chỗ tệp cài đặt, thư mục nhật ký. Dùng cho kiểm thử |

## 10. Kiểm thử

`cargo e2e [nhóm…]` (mã ở `crates/e2e`), khoảng 1,5 phút cho cả bộ. Nó tự dựng `vbctl` rồi mới thử. Mỗi nhóm có PipeWire, Xvfb, Chromium, engine và cổng riêng nên chạy song song, không đụng máy thật.

| Tùy chọn | Tác dụng |
|---|---|
| `--jobs N` | Số nhóm chạy cùng lúc, mặc định 2/3 số nhân. Chạy nhiều hơn thì từ bị đứt đôi dễ gặp hơn ([07](07-nhat-ky-cai-tien.md)) |
| `--app` | Engine chạy trong ứng dụng desktop thay cho `vbctl serve`, không hiện cửa sổ. Cần `pnpm build` trước |
| `--exe TỆP` | Thử chương trình khác có cùng lệnh, ví dụ bản Python dự phòng: `--exe voice_bridge.py` |
| `--src THƯ_MỤC` | Thử một bản mã khác, để so với bản hiện tại. Dùng dải cổng riêng nên chạy cùng lúc được |

Trang mô phỏng (`test/www/d.html`) nhận tham số trên URL để giả từng kiểu trang và lỗi. "Nhận dạng" là **đo cao độ**: mỗi từ là một nốt, nên biết chính xác từ nào mất và mất bao nhiêu ms đầu, cuối.

| Nhóm | Kiểm tra |
|---|---|
| `media_recorder`, `audio_worklet`, `webrtc` | MediaRecorder · AudioWorklet nhấn giữ trong shadow DOM · WebRTC |
| `track_processor` | `MediaStreamTrackProcessor`, đọc thẳng từng khối như Claude thật; bấm dừng là trang đóng được micro ngay. Mới, không có ở bộ Python |
| `interruptions` | Trang tự ngắt, tab tải lại, micro ảo bị xóa, hủy liên tục, hai lượt gối nhau, server thứ hai; câu đã nói không có trong nhật ký hay số đo |
| `broken_pages` | Nút hỏng và chuyển trang, trang chỉ nhận cú bấm thật, chữ về muộn |
| `sign_in` | Trang bật hộp đòi đăng nhập lúc bấm hoặc sau khi nghe xong; trang cho đọc thử mà có nút đăng nhập, kể cả nút hiện muộn: chuyển trang khác, báo cần đăng nhập, không đưa tiếng vào. Liên kết có chữ "sign in" trong câu dài thì không bị chặn. Không có ở bộ Python |
| `end_signal` | Học tin báo hết chữ, mạng chậm, trang thôi gửi tin đó, chữ đến sau cả tin đó |
| `restarts` | Server chết, tự nạp mã mới, hai profile, `Ctrl+C` giữa lượt; engine bị giết giữa lượt thì micro tự đóng; cùng trang mở thêm ở cửa sổ khác thì lệnh vẫn tới đúng cửa sổ của ta; trang xóa `sessionStorage` thì nhận lại được |
| `words` | Từ khóa từ ứng dụng: nút tiếng Đức chỉ bấm được khi có từ khóa; từ khóa cố tình sai không làm bấm nút gửi hay nút hủy; trang đòi đăng nhập thì báo đúng. Không có ở bộ Python |
| `locked_audio` | Bơm trong trang khi Chrome còn khóa âm thanh: không cờ autoplay, không ai bấm vào trang; đường bơm hỏng thì báo ngay |
| `mic` | `start`/`stop` với micro giả, rút micro giữa lượt. Chọn micro khác micro mặc định, rồi rút nó ra. Câu đã hủy: không để lại chữ ở đâu, lấy lại thì còn đủ từ cuối; chữ người dùng gõ dở thì vẫn được giữ |
| `consent` | Extension như cài từ Store: chưa bấm đồng ý thì engine từ chối và trang không bị đụng tới; đồng ý thì chạy ngay; rút lại thì dừng ngay. Không có ở bộ Python |
| `history` | Engine bị giết, bị tắt khi đang nói rồi khôi phục; Chrome tắt giữa câu rồi thử lại từ đĩa; chọn không lưu thì không có gì trên đĩa. Không có ở bộ Python |
| `first_turn` | Mở lại Chromium trước mỗi câu: câu đầu tiên phải đủ chữ. Không có ở bộ Python |
| `endurance` | 24 lượt liên tiếp, rò rỉ bộ nhớ và tệp mở |
| `stalls` | Trang bị đứng 130 ms mỗi 0,7 giây: đệm tự dày lên, không mất từ. Mới, không có ở bộ Python. Bắt được ngay cả khi thiếu bước mở khóa hay khối quá nhỏ |
| `long_stall` | Trang đứng lâu hơn cả lớp đệm, giữa câu: chỗ hở trong từ phải ngắn. Không có ở bộ Python |
| `claude` `grok` `chatgpt` `gemini` | Độ trễ, với độ trễ mô phỏng theo số đo thật. `tên@N` đặt `TAIL=N` |
| `hyprland` | Cửa sổ ẩn trên Hyprland **thật**. Không chạy mặc định, phải gọi riêng |
| `paste` | Dán chữ và clipboard, trong một Hyprland riêng ở workspace ẩn: ứng dụng đọc chậm tới 1,5 giây, có trình lịch sử clipboard chạy cùng, không ô nào nhận chữ. Không chạy mặc định vì cần Hyprland và cấu hình dán của Omarchy |
| `keys` | Từ lúc nhấn phím tới lúc chữ vào terminal, cũng trong Hyprland riêng, với engine, micro giả và trang chat giả: giữ, chạm, `Esc`, hoàn tác, đổi cửa sổ, khóa màn hình, phím đã có chủ, engine bị giết rồi khôi phục câu nói dở. Thêm `--app` thì thử cả khung nổi: hiện và ẩn 50 lần, bấm nút, đổi lên cạnh trên |

Tên cũ của các nhóm, còn trong `test/run.py` và trong nhật ký: `kieu_a`, `kieu_b`, `kieu_c`, `kieu_d` là bốn nhóm đầu theo thứ tự; `loi1` `interruptions` · `loi2` `broken_pages` · `ket` `end_signal` · `loi3` `restarts` · `khoa` `locked_audio` · `dong_y` `consent` · `ben` `endurance` · `dung` `stalls` · `hypr` `hyprland` · `dan` `paste`.

**So với bộ thử Python (`test/run.py`).** Mọi phép kiểm đều có mặt, giữ nguyên tên để đối chiếu. Hai phép soi bên trong `daemon.py` không chạy từ ngoài vào được, nên thành bài thử đơn vị của engine:

| Phép kiểm trong `test/run.py` | Ở bản Rust |
|---|---|
| Việc chạy ngầm không bị dọn mất khi đang chờ | `engine/mod.rs`: `background_work_finishes_and_is_let_go`. Rust không có việc bộ dọn rác lấy mất tác vụ, nên bài này kiểm phần còn ý nghĩa: cả ba việc chạy tới cùng, xong thì không giữ gì lại |
| Thiếu `XDG_RUNTIME_DIR` thì không dùng `/tmp` | `config.rs`: `socket_never_falls_back_to_a_shared_directory` |

Bốn phép của bộ Python không thử gì khi chạy với `vbctl`, vì bản Rust không có micro ảo và `pw-cat`. Bộ Rust đổi chúng thành phép có nghĩa tương ứng:

| Phép | Với bản Rust |
|---|---|
| "micro ảo bị xóa: tự tạo lại" | Track của lượt trước phải đóng hẳn, lượt sau tự dựng track mới. Với `--exe voice_bridge.py` vẫn xóa micro ảo như cũ |
| "Ctrl+C giữa lượt: không sót tiến trình" | Ngắt một lượt thu bằng micro giả, và đòi trước đó phải có tiến trình thu đang chạy |
| "micro ảo không giành làm mặc định" | Đòi thêm: không có nguồn âm thanh nào tên `voice-bridge` |
| "không rò rỉ", vế node âm thanh thừa | Đòi thêm: không còn `pw-record`, `ffmpeg` nào của engine |

Hai phép về trang hỏng (`broken_pages`) đòi đúng `dead.localhost -> ok.localhost`: bộ Python chỉ so chữ, nên trang tốt nối trước là đạt mà không hề chuyển trang.

Bộ Rust có thêm nhóm `paste`, `stalls`, `track_processor`, và bài thử cho chính "tai nghe" của nó (`speech.rs`): nghe lại đúng câu, và nhận ra khi mất từ đầu, mất từ cuối hay đứt giữa từ.

**Windows và macOS** có một bài thử riêng với trình duyệt thật, chạy trên máy của CI: `pnpm rust:chat-windows` (`crates/engine/tests/chat_windows.rs`). Mỗi trình duyệt: mở khi nó đang tắt và khi đang chạy, con trỏ về đúng chỗ cũ, trang ẩn vẫn trả lời, đưa ra, ẩn lại, đóng, và không đụng cửa sổ của người dùng.

**Đạt ở đây chưa có nghĩa là chạy trên trang thật.** Xem bài học số 1 ở [04-kinh-nghiem.md](04-kinh-nghiem.md).
