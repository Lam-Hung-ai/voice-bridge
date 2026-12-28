# Thay đổi

Ghi khi đổi phạm vi, thứ tự, hoặc **thứ sprint khác đang dựa vào**: hợp đồng dữ liệu trong `tests/contract`, mã lỗi, cách lưu cài đặt, giao thức với extension, tệp dùng chung ở [10](../10-ke-hoach-sprint.md), mục 2. Luật chung: [README](README.md).

| Mã | Ngày | Thay đổi | Vì sao | Sprint phải biết |
|---|---|---|---|---|
| TD-01 | 27/12/2026 | Từ 7 lên 9 sprint. Số cũ sang số mới: 2→3 (phím), 3→4 (lịch sử), 4→5 và 6 (nguồn; phát hành Linux), 5→7 (Windows), 6→8 (phát hành rộng). S2 mới hoàn toàn, nhận phần khay hệ thống từ sprint 3 cũ | QD-01 | Tất cả |
| TD-02 | 27/12/2026 | S2 tới S5 phải viết cho cả ba hệ điều hành. S7 đổi từ "viết bản Windows" thành "thử và sửa trên máy Windows, macOS thật" | QD-05, QD-06 | S2, S3, S4, S5, S7, S8 |
| TD-03 | 27/12/2026 | Bảng vấn đề của kế hoạch chuyển sang [loi.md](loi.md), "vấn đề 15" nay là L-15. Chi tiết từng sprint chuyển sang `docs/sprints/` | QD-07 | Tất cả |
| TD-S3-01 | 27/12/2026 | Trạng thái engine có thêm `talkKey`, `overlay`, `recording.endsInMs`. Lệnh socket mới `talk`. `vbctl press`, `release`, `toggle` chỉ gửi cạnh phím, không trả chữ và không tự dán nữa | Phím, nút và dòng lệnh phải đi chung một hàng đợi | S4, S5 |
| TD-S3-02 | 27/12/2026 | `UserDesktop::paste` trả về đã có người đọc hay chưa; thêm `locked`, `prepare_paste`, `leave_clipboard`, `watch_keys`. `desktop::detect()` trên Windows, macOS nay trả về `Portable` | Dán đúng lúc, và nghe phím | S5, S7 |
| TD-S3-03 | 27/12/2026 | Khuôn dữ liệu trạng thái chuyển từ `src/features/engine-status/` sang `src/shared/ipc/engine-view.ts` | Khung nổi cũng dùng | S4, S5 |
| TD-S3-04 | 27/12/2026 | Bản Linux cần thêm thư viện hệ thống `gtk-layer-shell` | Khung nổi không giành focus | S6 |
| TD-S4-01 | 27/12/2026 | Trạng thái engine có thêm `history`; `overlay` có thêm `interrupted`; `notice` có thêm `notSaved`. Lệnh socket mới `history`, `retryEntry`. Mã lỗi mới `HISTORY_UNAVAILABLE`, `RECORDING_GONE` | Màn hình lịch sử và khôi phục | S5 |
| TD-S4-02 | 27/12/2026 | `Config::with_talk_key` đổi thành `with_settings`: nhận cả phím nói và thời hạn giữ lịch sử. Cài đặt có khóa mới `keepHistory` | Cùng lấy từ một tệp | S5 |
| TD-S4-03 | 27/12/2026 | `drafts.txt` không còn được ghi; bản nháp vào lịch sử với `kind` là `draft` | L-10 | S6 |
| TD-S4-04 | 27/12/2026 | Giao diện theo dõi engine bằng `useEngineView()` trong `src/shared/ipc/` | Hai màn hình cùng dùng | S5 |
| TD-S5-01 | 27/12/2026 | Lệnh socket mới `applySettings`. `Config` có thêm `settings_file`; phím nói đang dùng nằm ở `Dictation`, `Config::talk_key` chỉ còn là giá trị lúc mới chạy. Mã lỗi mới `BAD_SHORTCUT`, `SETTINGS_NOT_SAVED` | Đổi cài đặt lúc đang chạy | S6, S7 |
| TD-S5-02 | 28/12/2026 | Trang được gửi thêm mã `SIGN_IN_NEEDED` (extension 0.28.1; engine cũ coi là `PAGE_FAILED`). Trang chưa đăng nhập không báo `start` nữa, và `listen()` từ chối ngay khi mọi nguồn đều chưa đăng nhập (QD-17). `cargo e2e` thêm nhóm `sign_in`, cổng DevTools của bài thử dời từ 19000 sang 19100 | Trang đòi đăng nhập giữa chừng phải nói đúng tên (L-S5-01) | S6, S7 |
