# Vì sao từ bị đứt đôi, và cách đưa âm thanh vào trang

Đọc khi sửa đường âm thanh trong `ext/page.js` (`prime`, `flush`, `play`, `clampLead`), khi chữ ra bị lặp từ, hoặc khi Chrome lên bản mới mà nhận dạng bỗng kém đi. Môi trường đo: Chromium và Chrome 159.0.8154.112, PipeWire 1.6.12, ngày 26/12/2026.

## 1. Tóm tắt

- **Triệu chứng:** trên trang giả, khoảng 2% số lượt có một từ nghe thành hai: nói "bay nam sau", ra "bay **bay** nam sau". Chỉ gặp khi trang nghe bằng WebAudio.
- **Nguyên nhân:** giữa track và WebAudio của trang, Chromium có một bộ đệm. Nó khởi đầu trống, vứt âm thanh tới quá sớm, và chỉ chứa được 6 khối. Cạn thì nó chèn một khối câm vào giữa từ.
- **Cách sửa (0.24.0):** ghi thẳng vào track, mở khóa bộ đệm rồi mới nạp trước, dùng khối 60 ms. Phải đủ cả ba.
- **Kết quả trên trang giả:** 17/813 lượt đứt từ còn 0 trong 994 lượt.
- **Trên trang thật:** chưa từng bắt gặp lỗi này, cả trước lẫn sau khi sửa. Trong bốn trang chỉ Grok có thể dính (mục 2). Bản mới đã chạy 126 lượt, lượt nào cũng đủ câu.

## 2. Âm thanh đi qua đâu

```
engine ─ khung 20 ms ─▶ page.js ─ khối 60 ms ─▶ track ─┬─▶ MediaRecorder ─────────────────────▶ Gemini, ChatGPT, Grok
                                                       ├─▶ [hàng đợi 10 khối] ─▶ MediaStreamTrackProcessor ─▶ Claude
                                                       └─▶ [bộ đệm 6 khối] ─▶ WebAudio ─▶ Grok
                                                                 ▲ chỗ đứt từ
```

Đo ngày 26/12/2026 bằng cách ghi lại tên các hàm trang gọi khi mở micro:

| Trang | Mở những gì | Đứt từ do bộ đệm WebAudio |
|---|---|---|
| Claude | `MediaStreamTrackProcessor` | Không đi qua |
| Gemini, ChatGPT | `MediaRecorder`, và một `AudioContext` không có `AudioWorklet` | Phần ghi âm không đi qua |
| Grok | `MediaRecorder`, và `AudioContext` có `AudioWorklet` | Có thể. Chưa biết trang gửi đi phần nào |

Trang có thể đổi cách đọc bất cứ lúc nào, nên đường âm thanh phải chạy tốt với cả ba.

Bộ đệm gây đứt từ là `WebAudioMediaStreamAudioSink` trong mã Chromium (`third_party/blink/renderer/modules/mediastream/webaudio_media_stream_audio_sink.cc`). Trang gọi `createMediaStreamSource()` là có nó, JavaScript không thấy và không chỉnh được. Hai bên của nó chạy theo hai nhịp khác nhau:

- **Bên ghi** (`OnData`): mỗi khối ta ghi vào track là một lần gọi.
- **Bên đọc** (`ProvideInput`): nhịp của thiết bị phát, mỗi khoảng 10,7 ms một lần trên máy đo.

## 3. Bộ đệm đó hoạt động thế nào

Rút gọn từ mã nguồn:

```
OnSetFormat(định dạng):              # chỉ chạy khi khối đầu tiên tới, hoặc khi cỡ khối đổi
    fifo = trống, sức chứa = 6 × ceil(nhịp đọc / cỡ khối) × cỡ khối

OnData(khối):
    nếu trang chưa đọc lần nào:  vứt khối
    nếu không còn chỗ:           vứt khối
    ngược lại:                   thêm vào fifo

ProvideInput():
    nếu chưa có định dạng:       thoát, KHÔNG tính là đã đọc
    đánh dấu trang đã đọc
    nếu fifo có đủ một khối:     lấy ra
    ngược lại:                   trả một khối toàn số 0      # chèn câm, không bỏ mẫu nào
```

Bốn hệ quả, mỗi cái là một cách hỏng:

| Tính chất | Hậu quả |
|---|---|
| Khởi đầu trống, không tự nạp trước | Hai nhịp chỉ cần lệch nhau 0,01 ms là hụt |
| Hụt thì trả **cả khối** toàn số 0 | Một từ có lỗ 10–20 ms ở giữa, máy nhận dạng nghe thành hai từ |
| Vứt khối tới trước lần đọc đầu tiên, mà lần đọc chỉ tính sau khi có định dạng | Gửi dồn ngay từ đầu là mất hết phần gửi dồn |
| Sức chứa tính theo **số khối** | Khối 20 ms chỉ chứa 120 ms, khối 60 ms chứa 360 ms |

## 4. Bốn chỗ hỏng, theo thứ tự đã tìm ra

### 4.1. Bơm qua `AudioContext` thì không nạp trước được
Bản 0.23.4 trở về trước phát tiếng bằng một `AudioContext` riêng nối ra track. Nó có đệm 60–240 ms, nhưng đệm đó nằm **trước** bộ đệm của Chromium. `AudioContext` luôn phát đúng nhịp thời gian thực, nên bộ đệm phía sau quanh quẩn ở mức 0–1 khối.

Bằng chứng: phát một tín hiệu liên tục, 15/15 chỗ đứt trùng đúng sự kiện `ProvideInput underrun` trong trace. Khối kế tiếp chỉ tới muộn 0,01–1,9 ms. Bên phát không có chỗ đứt nào.

### 4.2. Nạp trước quá sớm thì bị vứt hết
Chuyển sang ghi thẳng vào track và nạp trước 60 ms im lặng, vẫn hỏng 6/402 lượt. Trace cho thấy cả sáu khối gửi dồn đầu tiên đều bị vứt, vì trước đó chưa có khối nào nên Chromium chưa biết định dạng.

Vì vậy mất hai thứ cùng lúc: phần đệm, và **60–80 ms tiếng thật ở đầu câu**. Đo riêng bước này, mỗi ô 30 lượt:

| `AudioContext` của trang | Không mở khóa: mất tiếng đầu / có lỗ | Có mở khóa |
|---|---|---|
| Mặc định, 48 kHz | 30/30 · 2/30 | 0 · 0 |
| 16 kHz | 30/30 · 1/30 | 0 · 0 |
| `latencyHint: 'playback'` | 30/30 · 4/30 | 0 · 0 |

### 4.3. Khối 20 ms thì đệm quá mỏng
Mở khóa xong thì hết đứt từ (0/540). Nhưng 120 ms là không đủ khi trang bận: âm thanh đi qua luồng chính của trang, trang đứng bao lâu thì tiếng tới muộn bấy lâu. Cách cũ có đệm tới 240 ms nên chịu được, cách mới thì không.

Thử chặn luồng chính mỗi 0,7 giây một lần, trang WebAudio, mỗi ô 16 lượt, số lượt đúng từng từ:

| Mỗi lần chặn | 0.23.4 | Khối 20 ms | **Khối 60 ms** |
|---|---|---|---|
| 90 ms | 15 | 6 | **16** |
| 130 ms | 14 | 4 | **15** |
| 200 ms | 13 | 5 | **16** |

### 4.4. Nói xong mà ngừng gửi thì Claude chậm thêm 85 ms
Chỗ này chỉ trang thật mới lộ ra. Cả bộ thử đã đạt, nhưng Claude chậm hơn bản cũ, đo xen kẽ hai bản hai vòng đều vậy.

Sau cú bấm dừng, Claude phải nhận thêm vài khối âm thanh nữa mới đóng micro; không có thì nó đợi khoảng 100 ms. Micro thật chảy liên tục nên không bao giờ gặp. Bản đầu của 0.24.0 nói xong là ngừng gửi:

| Sau khi nói xong | Claude đóng micro | `pageProcessing` |
|---|---|---|
| 0.23.4: `AudioContext` chảy đều, khối 10 ms | 15 ms | 260 ms |
| Ngừng gửi | 108 ms | 345 ms |
| Gửi im lặng đúng nhịp, khối 60 ms | 157 ms | 400 ms |
| **Đưa ngay ba khối sau cú bấm dừng** | **10 ms** | **260 ms** |

Hàng đợi của `MediaStreamTrackProcessor` chứa 10 khối, đầy thì vứt khối **cũ nhất** (`frame_queue.h`). Khối 60 ms giữ được 600 ms lúc trang đứng, khối 10 ms chỉ được 100 ms. Lợi ích này đọc từ mã nguồn, chưa đo riêng.

## 5. Cách làm hiện nay

| Bước | Hàm trong `ext/page.js` | Vì sao |
|---|---|---|
| Đưa cho trang một track tự tạo | `pageMic()`, `likeMic()` | Track phải cư xử như micro thật, nếu không Gemini bỏ cuộc |
| Chưa nói thì im lặng chảy đều. Trang đã qua `prime()` thì thôi | `idle()` | Trang nào nghe theo cách ta không thấy cũng được mở khóa. Gửi thừa thì im lặng nằm lại trong bộ đệm, tiếng tới muộn thêm tới 60 ms |
| Trang nối track vào WebAudio: gửi ngay một khối im lặng | `prime()` | Cho Chromium biết định dạng |
| Đợi trang đọc ba nhịp, tối đa 300 ms | `j.pulled`, `untilHearing()` | Ba nhịp thì chắc chắn có một nhịp trọn vẹn sau khối đó |
| Có tiếng: nạp trước im lặng, rồi ghi tiếng nối theo | `play()` | Tiếng đang chờ gửi cũng tính là đệm, nên chỉ nạp phần còn thiếu |
| Gom 3 khung thành một khối, không ghi trước quá 240 ms | `put()`, `flush()` | Không bao giờ làm tràn bộ đệm |
| Cạn đệm thật: nạp lại, rồi ghi tiếp phần đang đợi | `play()` | Có thể đứt một chỗ, nhưng không mất tiếng. Tiếng dồn sau lúc trang đứng cũng là đệm, nên chỉ chèn phần còn thiếu (0.28.0) |
| Bấm dừng: đưa ngay ba khối im lặng, rồi mỗi nhịp một khối | `stopMic()`, `idle()` | Có trang phải nhận thêm vài khối mới đóng micro |

### Các con số
| Hằng số | Giá trị | Tính từ đâu |
|---|---|---|
| `BLOCK` | 60 ms | 6 khối = 360 ms, đủ cho mức đệm lớn nhất. Lớn hơn nữa thì phải chờ gom lâu hơn |
| `ROOM` | 240 ms | 240 + khối đang ghi 60 + im lặng còn sót lúc mở khóa 60 = 360 |
| `leadFor(late)` | `late` + 70 ms | Khung đầu của khối phải đợi thêm 40 ms cho đủ khối, cộng 30 ms dự phòng |
| `clampLead` | 80–240 ms | Dưới 80 thì hết phần dự phòng. Trên 240 thì `ROOM` giữ lại, không có tác dụng |
| Mức đệm lượt đầu | 140 ms | Chưa biết trang bận cỡ nào. Sau đó tự học, lưu ở `recipe.lead` |

**Đổi một số thì tính lại các số kia.** Cỡ khối phải giữ nguyên suốt một lượt: đổi giữa chừng thì Chromium dựng lại bộ đệm, trống như lúc đầu.

## 6. Bài thử bắt lỗi này

| Nhóm | Bắt được gì |
|---|---|
| `endurance` | Đứt từ ngẫu nhiên. Một lần chạy chỉ hơn 20 lượt, muốn đo tỷ lệ thì chạy nhiều bản cùng lúc |
| `stalls` | Trang đứng 130 ms. Bỏ bước mở khóa hoặc về khối 20 ms là hỏng ngay, không cần may rủi |
| `long_stall` | Trang đứng lâu hơn cả lớp đệm. Chèn thừa im lặng như trước 0.28.0 là hỏng |
| `track_processor` | Trang đọc track như Claude thật. Nói xong mà ngừng gửi thì đóng micro mất 103 ms, bài thử báo hỏng |
| `claude`, `grok`, `gemini` | Mất bao nhiêu ms ở đầu và cuối câu |

```bash
cargo e2e stalls track_processor                                   # nhanh, chạy sau mỗi lần sửa đường âm thanh
cargo e2e --jobs 9 $(printf 'endurance %.0s' {1..9})     # khoảng 200 lượt, 45 giây
```

Lỗi hiếm cần cỡ mẫu lớn: muốn chắc 95% rằng tỷ lệ hỏng dưới 1% thì cần khoảng 300 lượt liền không lỗi.

## 7. Đo lại khi Chrome lên bản mới

Đoạn dưới đo thẳng bộ đệm của Chromium, không cần Voice bridge. Mở một trang trống trên `localhost`, bấm vào trang một lần, rồi dán vào Console. Tín hiệu là mức 0,5 không đổi, nên chỗ nào về 0 là chỗ bị chèn câm.

```js
async function doBoDem({ moKhoa = true, khoi = 60, dem = 120, luot = 20 } = {}) {
  const N = 48000, zz = ms => new Promise(r => setTimeout(r, ms)), kq = { luot, coLo: 0, matTieng: 0 };
  const thu = `registerProcessor('thu', class extends AudioWorkletProcessor {
    constructor() { super(); this.b = []; this.port.onmessage = () => this.port.postMessage(this.b); }
    process(i) { this.b.push(i[0][0]?.slice() ?? new Float32Array(128)); return true; } })`;
  const url = URL.createObjectURL(new Blob([thu], { type: 'text/javascript' }));
  for (let k = 0; k < luot; k++) {
    const track = new MediaStreamTrackGenerator({ kind: 'audio' }), w = track.writable.getWriter(), ctx = new AudioContext({ sampleRate: N });
    await ctx.audioWorklet.addModule(url);
    const tai = new AudioWorkletNode(ctx, 'thu'); let at = 0;
    const ghi = muc => { const n = khoi * 48; w.write(new AudioData({ format: 'f32', sampleRate: N, numberOfFrames: n, numberOfChannels: 1, timestamp: Math.round(at / 0.048), data: new Float32Array(n).fill(muc) })); at += n; };
    ctx.createMediaStreamSource(new MediaStream([track])).connect(tai);
    if (moKhoa) ghi(0);
    await zz(100);
    for (let ms = 0; ms < dem; ms += khoi) ghi(0);
    const t0 = performance.now(), dai = 900;
    for (let ms = 0; ms < dai; ms += khoi) { await zz(t0 + ms - performance.now()); ghi(.5); }
    ghi(0); await zz(400);
    const mau = await new Promise(r => { tai.port.onmessage = e => r(e.data.flatMap(x => [...x])); tai.port.postMessage(0); });
    await ctx.close();
    const co = mau.map(v => v > .25), dau = co.indexOf(true), cuoi = co.lastIndexOf(true), tieng = co.filter(Boolean).length;
    if (cuoi - dau + 1 > tieng) kq.coLo++;
    if (tieng < dai * 48) kq.matTieng++;
  }
  return kq;
}
await doBoDem({ moKhoa: true });             // đúng cách:        coLo 0,  matTieng 0
await doBoDem({ moKhoa: false });            // không mở khóa:    coLo 19, matTieng 20
await doBoDem({ moKhoa: true, khoi: 20 });   // khối nhỏ, bị tràn: coLo 0,  matTieng 20
```

Các số trên đo ngày 26/12/2026, mỗi dòng 20 lượt.

- Dòng đầu mà khác 0: Chromium đã đổi cách làm. Đọc lại tệp mã ở mục 2 rồi tính lại mục 5.
- `getUserMedia` báo lỗi ngay từ lượt đầu: xem `MediaStreamTrackGenerator` cho âm thanh còn không. Đó là API riêng của Chromium.

**Muốn thấy tận mắt chỗ cạn đệm:** ghi trace với hai hạng mục `disabled-by-default-mediastream` và `disabled-by-default-audio`, rồi tìm:

| Sự kiện | Nghĩa là |
|---|---|
| `WebAudioMediaStreamAudioSink::ProvideInput underrun` | Cạn đệm, vừa chèn một khối câm |
| `WebAudioMediaStreamAudioSink::OnData FIFO full` | Tràn, vừa vứt một khối |
| `OnData` mà ngay sau không có `OnData under lock` | Bị vứt vì trang chưa đọc lần nào |

## 8. Những hướng đã thử và loại

| Hướng | Vì sao loại |
|---|---|
| Tin tới trễ nên xếp lịch hụt | Đệm của ta còn từ 59 ms ở mọi lượt hỏng |
| Máy quá tải | Tải nặng chỉ làm dễ gặp hơn. Bản mới chạy 9 nhóm cùng lúc vẫn 0 lỗi |
| Loa mặc định thay cho `sinkId: none` | Tệ hơn: 11/133 lượt hỏng |
| Quay về micro ảo | Vẫn qua cùng bộ đệm đó: 1/132 lượt hỏng. Chỉ chạy trên Linux |
| Tăng đệm của `AudioContext` | Đệm nằm sai chỗ, xem 4.1 |
| Claude nghe bằng WebAudio | Sai, dù đã ghi vào tài liệu một thời gian. Trang giả tên `claude` nghe bằng WebAudio nên ai cũng tưởng trang thật cũng vậy. Đo trang thật mới biết |
| Claude chậm vì tiếng tới muộn hơn | Có muộn hơn, nhưng chỉ khoảng 14 ms. Phần lớn là do mục 4.4 |
| Dời việc ghi track sang Worker để tránh luồng chính | Chưa thử. Trang có thể chặn Worker bằng CSP, và tin vẫn phải qua luồng chính một lần |

## 9. Giới hạn còn lại

- Trang đứng liền quá khoảng 200 ms vẫn hụt tiếng. **Từ 0.28.0 chỗ hở ngắn hơn hẳn.** Trước đó mỗi lần hụt, `play()` chèn đủ 140–240 ms im lặng vào giữa từ, dù ngay sau đó tiếng đang dồn sẵn. Nay engine gửi kèm đồng hồ của lượt (`t`), nên trang biết khung này tới muộn hơn khung nhanh nhất bao nhiêu, tức là phía sau còn dồn bấy nhiêu tiếng, và chỉ chèn phần thiếu. Đo ở nhóm `long_stall`, chỗ hở dài nhất trong một từ:

  | Trang giả nghe bằng | 0.27.0 | 0.28.0 |
  |---|---|---|
  | `MediaStreamTrackProcessor`, như Claude | 230–300 ms | 60 ms, đủ chữ 3/3 |
  | WebAudio | 410–530 ms | 170–290 ms |

  Chưa đo trên trang thật đã đăng nhập.
- Trang nối WebAudio **sau khi** ta đã bắt đầu gửi tiếng thì đoạn trước đó mất, và phần nạp trước không vào được bộ đệm. Từ lượt thứ hai trở đi `untilHearing()` nhớ là trang có dùng WebAudio nên đợi; lượt đầu tiên trên một trang mới thì chưa biết.
- Lượt đầu trên một trang hay đứng có thể bị đứt một từ, vì đệm chưa kịp học. **Từ 27/12/2026 engine tự giữ đệm 240 ms cho câu đầu tiên sau khi mở trang** (`Pacer::for_fresh_page`), không đổi extension. Trước đó câu này bắt đầu với đệm chỉ 60 ms: trang mở micro chậm nên tiếng dồn sẵn được tính là đệm, trong khi nó đi thành nhiều tin và trang có thể đứng ngay sau tin đầu. Đo trên 24 máy CI, mỗi câu một Chromium mới: 2/672 câu hỏng với cách cũ, 0/1342 với đệm dày. Trang đứng quá 240 ms thì vẫn đứt, và không thể đệm dày hơn (bộ đệm chỉ chứa 360 ms). Engine biết là đã hụt nên phát lại câu đó một lần; trang đã qua một lượt thì không còn đứng như vậy.
- WebRTC chưa đọc mã Chromium, chỉ biết bài thử `webrtc` đạt.

## 10. Kết quả trên trang thật

Ngày 26/12/2026, Chrome 159, câu mẫu giọng tổng hợp phát từ file, nhả phím đúng lúc dứt lời.

**Đủ chữ:** 126/126 lượt với các bản 0.24, gồm cả bản dò lỗi (Claude 64, Grok 26, ChatGPT 18, Gemini 18). Không lượt nào lặp từ. Riêng bản cuối: 20 lượt ngắn và 4 lượt dài 34 giây, câu dài ra đủ 120 từ trên cả bốn trang.

**Độ trễ của bản cuối**, 5 lượt mỗi trang, tổng ms:

| Trang | 0.24.0: trung vị (thấp–cao) | 0.23.4 |
|---|---|---|
| Claude | 676 (670–954) | 645 (603–777), 12 lượt cùng buổi |
| Grok | 892 (816–1422) | 857 (809–994), đo khoảng 19 giờ |
| ChatGPT | 1312 (1284–1729) | 1339 (1263–1843), đo khoảng 19 giờ |
| Gemini | 1502 (1486–1596) | 1549 (1525–1580), đo khoảng 19 giờ |

Chỉ cột của Claude là so được trực tiếp. Bản mới chậm hơn khoảng 30 ms, vì phải chờ gom đủ khối.

**Trang thật có đứng thật.** Ngay sau khi tải lại, đệm tự học lên tới 240 ms; Grok thường ở mức 150–210. Trong 20 lượt cuối có 3 lần hụt tiếng (Grok 2, Claude 1), không mất chữ lần nào. Vì vậy đừng hạ mức đệm tối đa.

**Chưa thử:** giọng thật qua micro thật, Windows, macOS.
