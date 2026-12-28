# Số đo và độ trễ

Mọi số ở đây tính từ lúc **nhả phím** (hoặc hết file) tới lúc có chữ, đơn vị ms trừ khi ghi khác.

## 1. Ý nghĩa các trường

```
nhấn ─ firstFrame ─▶ khung âm thanh đầu
begin ─ micOpen ─▶ trang thật sự nghe   (= pageMicOpen + pageListening + đường truyền)
nhả ─ drain ─▶ bấm dừng ─ micClose ─▶ micro đóng
        bấm dừng ─ pageProcessing ─▶ chữ đổi lần cuối ─ settle ─▶ trả chữ
nhả ──────────────────────────── total ──────────────────────────▶
```

Tên khóa đổi sang tiếng Anh ngày 27/12/2026. **Các bảng đo từ mục 2 trở đi giữ tên cũ**, vì đo lúc đó. `vbctl stats` đọc được cả dòng ghi bằng tên cũ.

| Tên | Tên cũ | Nghĩa |
|---|---|---|
| `firstFrame` | `thu_dau_tien` | Nhấn phím tới khung âm thanh đầu |
| `micOpen` | `mo_mic` | Ra lệnh tới lúc trang thật sự nghe |
| `pageMicOpen`, `pageListening` | `trang_mo`, `cho_trang_nghe` | Hai phần của `micOpen` đo trong trang |
| `backlog` | `ton_dong` | Tiếng còn chờ phát lúc nhả phím |
| `drain` | `xa` | Nhả phím tới lúc bấm dừng |
| `extraCapture` | `thu_them` | Thu thêm bao lâu sau khi nhả phím, nằm trong `drain` |
| `micClose` | `dong_mic` | Bấm dừng tới lúc micro đóng |
| `pageProcessing` | `trang_xu_ly` | Bấm dừng tới lần cuối chữ đổi |
| `settle` | `cho_on_dinh` | Chờ cho chắc là hết chữ |
| `total` | `tong` | Nhả phím tới lúc có chữ |
| `settledBy` | `chot` | Trả chữ nhờ `endSignal` (tin báo hết chữ) hay `stillText` (chữ đứng yên) |
| `noiseVoiceLevels` | `nen_giong` | Độ to của nền và của giọng |
| `gaps`, `quietGaps` | `hut_tieng`, `hut_luc_im` | Số lần thiếu âm thanh: giữa lúc nói (phải là 0), lúc im (vô hại). `gaps` có trong `turns.jsonl` từ 27/12/2026; cột "hụt" của `vbctl stats` đếm số lượt bị |
| `pageBufferMs`, `targetBufferMs` | `dem_trang_ms`, `dem_dat_ms` | Đệm trong trang: thấp nhất và cao nhất; mức muốn có |
| `skippedSilenceMs` | `bo_im_lang_ms` | Im lặng đã bỏ bớt |
| `charsPerSecond` | `nhip`, `nhip_chu` | Ký tự trên giây có tiếng |
| `segments` | `so_doan` | Số lần trang phải mở micro |
| `recordedSeconds` | `giay_noi` | Bản thu dài bao nhiêu giây |
| `host`, `failover` | `trang`, `chuyen_trang` | Trang đã trả chữ; đã chuyển từ trang nào sang trang nào |
| `replayed` | Mới | Câu đầu sau khi mở trang bị hụt tiếng nên đã phát lại một lần. Có trong `turns.jsonl` |
| `maybeIncomplete`, `lateText`, `warnings` | `nghi_thieu`, `text_muon`, `canh_bao` | Nghi thiếu chữ; chữ ra thêm sau khi đã trả; cảnh báo lúc thu |
| `unlockedBy` | `mo_khoa` | Cách mở khóa âm thanh của trang |
| `time` | `luc` | Giờ Unix, chỉ có trong `turns.jsonl` |

Xem của máy mình: `vbctl stats`, dữ liệu gốc ở `~/.local/state/voice-bridge/turns.jsonl`.

## 2. Bản 0.20.2 trên trang thật

### Giọng thật, micro thật (Claude)

10 lượt bằng F9, câu 4–64 giây, Việt lẫn Anh, 25/12/2026. 10/10 ra chữ, 0 lỗi, 0 lần chữ về muộn, cả 10 đều chốt nhờ `tin kết thúc`.

| Khâu | 0.19 (14 lượt): trung vị (thấp–cao) | 0.20.2 (10 lượt) |
|---|---|---|
| **Tổng** | 1294 (717–1543) | **518** (456–645) |
| `xa` | 488 (84–604) | 108 (54–237) |
| `trang_xu_ly` | 282 (265–320) | 292 (266–312) |
| `cho_on_dinh` | 504 (346–711) | 112 (93–117) |

- Câu 64 giây mất 518 ms, câu 4 giây mất 456 ms: độ dài không ảnh hưởng.
- `thu_dau_tien` của lượt đầu vẫn là 481 ms vì micro ngủ. Một lượt khác có chữ đầu viết thường, có thể đã mất từ đầu; chưa chứng minh được.
- `nhip` tăng từ khoảng 16 lên 26 vì cách đo mới tính ít khung "có tiếng" hơn khi giọng nhỏ. Ngưỡng 8 của `sparse()` vì vậy kém nhạy hơn trước với trang hay cụt (Gemini).

### Câu mẫu phát từ file

25/12/2026. Câu thật 4–8 giây, hội thoại hai người, **trộn tiếng ồn giả có phổ như micro của máy**.

| Trang | Khi nhả phím | Lượt | Ra chữ | Tổng: trung vị (thấp–cao) | `xa` | `trang_xu_ly` | `cho_on_dinh` |
|---|---|---|---|---|---|---|---|
| **Claude** | 200 ms sau khi dứt lời | 5 | 5/5 đủ câu | **455** (427–493) | 61 | 288 | 106 |
| **Claude** | Ngay khi dứt lời (khó nhất) | 10 | 10/10 đủ câu | **681** (617–719) | 286 | 285 | 110 |
| Grok | 200 ms sau | 6 | 6/6 đủ câu | **600** (530–699) | 48 | 441 | 104 |
| ChatGPT | 200 ms sau | 5 | 5/5 đủ câu | 1305 (1028–1589) | 49 | 1038 | 202 |
| Gemini | 200 ms sau | 5 | 3/5, cụt 2 | 1455 (1418–1694) | 442 | 811 | 201 |

- Claude và Grok cần **ba lượt đầu để học** tin báo hết chữ; ba lượt đó khoảng 760–1470 ms. Cả hai trang tự học, không có dòng nào viết riêng.
- ChatGPT và Gemini chậm do phần của trang, Voice bridge không rút thêm được nhiều.
- Gemini cụt là lỗi đã biết ([04](04-kinh-nghiem.md), mục 3), không phải do bản này.
- `thu_them` là 40 ms khi đã dứt lời từ trước, bản cũ là 300 ms khi nền ồn.

## 3. Trước khi sửa: giọng thật, micro thật (Claude, bản 0.19)

12 lượt liên tiếp, 57 giây nói, 25/12/2026. 12/12 ra chữ, 0 lỗi.

| Khâu | Trung vị | Thấp / cao | File mẫu (10 lượt) | Do ai |
|---|---|---|---|---|
| **Tổng** | **1343** | 708 / 1543 | 1060 | |
| `xa` | 496 | 74 / 604 | 323 | Voice bridge |
| `trang_xu_ly` | 286 | 265 / 320 | 285 | Claude |
| `cho_on_dinh` | 524 | 344 / 711 | 487 | Voice bridge |
| `mo_mic` | 180 | 154 / 562 | 181 | Claude (không tính vào tổng) |
| `thu_dau_tien` | 79 | 71 / **491** | 86 | PipeWire |

- Độ dài câu gần như không ảnh hưởng: câu 10,5 giây mất 1145, câu 1,5 giây mất 1248.
- `xa` cao vì **nền ồn** (đỉnh khung im: p5 = 443, p50 = 1067, p95 = 2246). Voice bridge tưởng còn đang nói nên chờ hết 300 ms của `POST`.
- `thu_dau_tien` = 491 chỉ ở lượt đầu, khi thiết bị vừa ngủ dậy. Lượt đó có thể mất chữ đầu.
- Độ chính xác chưa được người nói xác nhận.

## 4. Bốn trang, file mẫu (bản 0.18)

Sáu lượt mỗi trang, hội thoại **hai người** 5–8 giây, tiếng Việt. "Đủ câu" là không cụt, **không phải** đúng từng từ.

| Trang | Đủ câu | Trung vị | Thấp / cao | Mở micro | Nhận xét |
|---|---|---|---|---|---|
| Grok | 6/6 | 967 | 734 / 1034 | 111–188 | Hay nghe sai cụm đầu, kể cả khi đã đợi 0,6 giây |
| Claude | 6/6 | 1215 | 897 / 1491 | 154–181 (lượt đầu 822) | Sát lời nhất, dấu câu tốt |
| ChatGPT | 6/6 | 1274 | 1235 / 1567 | 52–127 | Tốt, đôi khi sai từ |
| Gemini | **3/6** | 1382–1697 khi đủ | tới 9202 khi phát lại | 74–103 | Hay bỏ câu cuối |

Trang nào xử lý thế nào: Claude truyền qua WebSocket, chữ hiện khi đang nói. Grok dùng MediaRecorder + WebAudio, chữ hiện theo từng giây. ChatGPT gửi sau khi dừng, nên phần của trang lớn nhất (khoảng 0,8–1,3 giây). Gemini gửi từng gói khoảng 60 ms qua XHR; chữ có vẻ chỉ hiện sau khi dừng.

## 5. Trang mô phỏng (để so khi sửa mã)

Trường hợp khó nhất: nói ngay lúc nhấn, phần lớn nhả ngay sau từ cuối. 41/41 lượt đủ chữ (bản 0.20.2), không mất âm đầu hay cuối (sai số 10–30 ms), 0 lần hụt tiếng.

| Nhóm | Trung vị / p95 (`tong`) | Riêng trang giả lập mất |
|---|---|---|
| `claude` | 589 / 1461 | 70 |
| `grok` | 720 / 1555 | 120 |
| `gemini` | 1291 / 2142 | 650 |
| `chatgpt` | 1520 / 2020 | 950 |

p95 chủ yếu là vài lượt đầu, khi chưa học được `settle` và `tail`.

**Dò `TAIL`:** 0 khung bắt đầu mất tới 60 ms âm cuối, 3 khung không mất. Chọn 5 để còn dư.

## 6. Bộ nhớ của các cửa sổ chat ẩn

Đo ngày 27/12/2026, Chromium 159, profile trống, chưa đăng nhập, extension 0.28.0. Mỗi số là tổng PSS của mọi tiến trình của trình duyệt, 25 giây sau khi mở trang. Đo một lần.

| Đang mở | Tổng | Thêm |
|---|---|---|
| Chưa có trang chat nào | 456 MB | |
| Gemini | 570 MB | 114 MB |
| Gemini, ChatGPT | 615 MB | 45 MB |
| Gemini, ChatGPT, Claude | 787 MB | 172 MB |

- Trình duyệt đang mở sẵn thì chỉ tốn cột "Thêm". Trình duyệt đang tắt thì thêm cả phần nền.
- **Chưa đăng nhập nên chỉ là mức sàn.** Claude mới tới trang đăng nhập. Trang đã đăng nhập và mở nhiều giờ thì chưa đo.

## 7. Việc nên làm tiếp để giảm độ trễ

| Việc | Bớt được (ước tính) | Rủi ro |
|---|---|---|
| Không chờ `HANG` khi nhả phím mà âm cuối đang tắt dần rõ rệt | ~100, chỉ khi nhả sớm | Cắt mất phụ âm cuối nhỏ |
| Bớt `TAIL` hoặc phần tồn đọng | 40–80 | Đã thử giảm đệm: ngắt đôi từ |
| Giữ micro thật sẵn sàng | Không giảm tổng, nhưng lượt đầu không mất chữ | Hệ thống luôn báo micro đang dùng |

Phần Voice bridge tự thêm giờ còn khoảng 170 ms khi dứt lời rồi mới nhả phím; phần còn lại là của trang.
