# Số đo và độ trễ

Mọi số ở đây tính từ lúc **nhả phím** (hoặc hết file) tới lúc có chữ, đơn vị ms trừ khi ghi khác.

## 1. Ý nghĩa các trường

```
nhấn ─ thu_dau_tien ─▶ khung âm thanh đầu
begin ─ mo_mic ─▶ trang thật sự nghe   (= trang_mo + cho_trang_nghe + đường truyền)
nhả ─ xa ─▶ bấm dừng ─ dong_mic ─▶ micro đóng
        bấm dừng ─ trang_xu_ly ─▶ chữ đổi lần cuối ─ cho_on_dinh ─▶ trả chữ
nhả ──────────────────────────── tong ──────────────────────────▶
```
`ton_dong`: tiếng còn chờ phát lúc nhả phím · `hut_tieng`: số lần thiếu âm thanh giữa chừng, phải là 0 · `nhip`: ký tự trên giây có tiếng · `so_doan`: số lần trang phải mở micro.

Xem của máy mình: `./webstt.py stats`, dữ liệu gốc ở `~/.local/state/webstt/turns.jsonl`.

## 2. Giọng thật, micro thật (Claude, bản 0.19)

12 lượt liên tiếp, 57 giây nói, 25/12/2026. 12/12 ra chữ, 0 lỗi.

| Khâu | Trung vị | Thấp / cao | File mẫu (10 lượt) | Do ai |
|---|---|---|---|---|
| **Tổng** | **1343** | 708 / 1543 | 1060 | |
| `xa` | 496 | 74 / 604 | 323 | webstt |
| `trang_xu_ly` | 286 | 265 / 320 | 285 | Claude |
| `cho_on_dinh` | 524 | 344 / 711 | 487 | webstt |
| `mo_mic` | 180 | 154 / 562 | 181 | Claude (không tính vào tổng) |
| `thu_dau_tien` | 79 | 71 / **491** | 86 | PipeWire |

- Độ dài câu gần như không ảnh hưởng: câu 10,5 giây mất 1145, câu 1,5 giây mất 1248.
- `xa` cao vì **nền ồn** (đỉnh khung im: p5 = 443, p50 = 1067, p95 = 2246). Webstt tưởng còn đang nói nên chờ hết 300 ms của `POST`.
- `thu_dau_tien` = 491 chỉ ở lượt đầu, khi thiết bị vừa ngủ dậy. Lượt đó có thể mất chữ đầu.
- Độ chính xác chưa được người nói xác nhận.

## 3. Bốn trang, file mẫu (bản 0.18)

Sáu lượt mỗi trang, hội thoại **hai người** 5–8 giây, tiếng Việt. "Đủ câu" là không cụt, **không phải** đúng từng từ.

| Trang | Đủ câu | Trung vị | Thấp / cao | Mở micro | Nhận xét |
|---|---|---|---|---|---|
| Grok | 6/6 | 967 | 734 / 1034 | 111–188 | Hay nghe sai cụm đầu, kể cả khi đã đợi 0,6 giây |
| Claude | 6/6 | 1215 | 897 / 1491 | 154–181 (lượt đầu 822) | Sát lời nhất, dấu câu tốt |
| ChatGPT | 6/6 | 1274 | 1235 / 1567 | 52–127 | Tốt, đôi khi sai từ |
| Gemini | **3/6** | 1382–1697 khi đủ | tới 9202 khi phát lại | 74–103 | Hay bỏ câu cuối |

Trang nào xử lý thế nào: Claude truyền qua WebSocket, chữ hiện khi đang nói. Grok dùng MediaRecorder + WebAudio, chữ hiện theo từng giây. ChatGPT gửi sau khi dừng, nên phần của trang lớn nhất (khoảng 0,8–1,3 giây). Gemini gửi từng gói khoảng 60 ms qua XHR; chữ có vẻ chỉ hiện sau khi dừng.

## 4. Trang mô phỏng (để so khi sửa mã)

Trường hợp khó nhất: nói ngay lúc nhấn, phần lớn nhả ngay sau từ cuối. 40/40 lượt đủ chữ, không mất âm đầu hay cuối (sai số 10–30 ms), 0 lần hụt tiếng.

| Nhóm | Trung vị / p95 (`tong`) | Riêng trang giả lập mất |
|---|---|---|
| `claude` | 723 / 1415 | 70 |
| `grok` | 772 / 1552 | 120 |
| `gemini` | 1304 / 2139 | 650 |
| `chatgpt` | 1522 / 2025 | 950 |

p95 chủ yếu là vài lượt đầu, khi chưa học được `settle` và `tail`.

**Dò `TAIL`:** 0 khung bắt đầu mất tới 60 ms âm cuối, 3 khung không mất. Chọn 5 để còn dư.

## 5. Việc nên làm tiếp để giảm độ trễ

| Việc | Bớt được (ước tính) | Rủi ro |
|---|---|---|
| Nhận biết dứt lời tốt hơn khi nền ồn (`Audio.add`, `POST`) | ~200 | Ngưỡng cao quá thì cắt mất âm cuối nhỏ |
| Giảm `settle` với Claude. 12 lượt thật không lần nào có `late` | 200–250 | Mất chữ cuối; vẫn còn `late` để phát hiện |
| Dùng tín hiệu kết nối nhận dạng đã đóng thay cho chờ chữ đứng yên | Phần lớn `cho_on_dinh` | Phải tìm dấu hiệu chung cho mọi trang |
| Giữ micro thật sẵn sàng | Không giảm tổng, nhưng lượt đầu không mất chữ | Hệ thống luôn báo micro đang dùng |

Hai việc đầu ước tính đưa giọng thật xuống khoảng 900 ms.
