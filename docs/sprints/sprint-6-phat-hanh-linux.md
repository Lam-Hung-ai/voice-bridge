# Sprint 6: phát hành bản Linux

| | |
|---|---|
| Trạng thái | Đã gộp vào `main` (PR #20); đã công bố `v0.1.0` (29/12/2026); người dùng xác nhận dùng ổn định trên Omarchy; chờ S6-QA-05 |
| Phụ thuộc | S3, S4, S5 đã đóng; extension được Store duyệt (S1) |
| Chạy song song với | S7 |
| Vùng mã | `.github/workflows/`, phần gói cài của `src-tauri/tauri.conf.json`, tài liệu cho người dùng |
| Câu hỏi chặn | Không |

## Mục tiêu
Người lạ tự cài và nói được trong 5 phút, rồi **công khai cho Omarchy**.

## Không làm
`.deb`, máy Hyprland ngoài Omarchy (L-26). Tự cập nhật; ở đây chỉ báo có bản mới.

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S6-OPS-01 | Gói cài cho Arch | Cài và gỡ bằng `pacman` | ☑ |
| S6-OPS-02 | CI dựng gói từ đúng commit phát hành, kèm mã kiểm tra tệp (L-24) | Không dựng tay trên máy ai | ☑ Thẻ `v0.1.0` (29/12/2026) đã tạo được bản nháp; chủ dự án cho công bố cùng ngày |
| S6-QA-01 | Thử tự động trên cửa sổ thật. Phần điều khiển chỉ có trong bản thử (L-24) | Bản phát hành không chứa nó | ☑ `pnpm test:native`. Không dùng WebdriverIO, xem [09](../09-khung-ung-dung-desktop.md), mục 7 |
| S6-APP-01 | Báo có bản mới: mỗi ngày hỏi GitHub một lần, tắt được, không gửi gì về người dùng (L-25) | Mất mạng thì im lặng | ☑ |
| S6-APP-02 | Nút "Báo lỗi": gom phiên bản, tình trạng nguồn, nhật ký; cho xem trước rồi mới gửi | Không có nội dung nói, tên hay email tài khoản | ☑ |
| S6-QA-02 | Kiểm bốn trang thật mỗi ngày trên máy của người dùng, báo sớm khi trang đổi giao diện (RR-06) | Không gửi tin nhắn, không chen vào lúc họ đang nói | ☑ `scripts/check-real-pages.sh`, thử với `vbctl` giả. Chưa chạy với trang thật đã đăng nhập; người dùng tự bật, xem [03](../03-van-hanh-go-loi.md), mục 2 |
| S6-QA-03 | Cài mới, nâng cấp từ bản trước, gỡ trên máy Omarchy sạch. Gỡ thì dọn phím đã gán, cửa sổ ẩn, màn hình ảo; hỏi trước khi xóa lịch sử | Lịch sử còn nguyên sau khi nâng cấp | ☑ `packaging/arch/test-lifecycle.sh`, chạy trong `release.yml`: cài, cài đè và gỡ lúc ứng dụng đang chạy. Lịch sử không bao giờ tự bị xóa; pacman in ra lệnh xóa. Còn thiếu: nâng cấp từ một bản đã công khai, và thử trên máy Omarchy thật |
| S6-DOC-01 | Hướng dẫn cho người dùng, Việt và Anh, ghi rõ phiên bản Omarchy và trình duyệt đã thử | README hiện viết cho người phát triển | ☑ Đã có ảnh chụp, dùng dữ liệu mẫu |
| S6-QA-04 | Rà danh sách trước phát hành trong [hướng dẫn Tauri](../TAURI2_PRODUCTION_ENGINEERING_GUIDE.md), mục 17.2 | Mục nào không áp dụng thì ghi lý do | ☑ Bảng dưới. Rà lại lần nữa ngay trước khi công khai |
| S6-QA-05 | Một người dùng Omarchy chưa biết dự án tự cài | Nói được câu đầu trong 5 phút, không dùng dòng lệnh | ☐ |

## Rà danh sách trước phát hành (S6-QA-04)

Rà ngày 27/12/2026, theo [hướng dẫn Tauri](../TAURI2_PRODUCTION_ENGINEERING_GUIDE.md), mục 17.2.

| Mục | Kết quả |
|---|---|
| Mọi kiểm tra bắt buộc đạt trên commit phát hành | Có. `release.yml` không tạo bản nháp nếu `quality-gate` của commit đó chưa đạt, hoặc commit không nằm trên `main` |
| Đã xác nhận hệ điều hành, kiến trúc, WebView | Omarchy 4.6, x86_64, WebKitGTK 2.54. ARM và bản khác: chưa thử, README ghi rõ |
| Thử cửa sổ thật và gói đã cài | Có, `pnpm test:native` và `release.yml` |
| Quyền và CSP trong bản đã đóng gói | Có, trong `tests/native`: khung nổi bị từ chối, trang lạ không mở được, `eval` và mạng ngoài bị chặn |
| Không có công cụ thử, giao diện giả trong bản phát hành | Có. Trình điều khiển nằm ngoài ứng dụng. WebKit chỉ cho lái khi biến `TAURI_WEBVIEW_AUTOMATION` được đặt lúc mở |
| Chuyển dữ liệu cũ, khôi phục | Có bài thử cho lịch sử và cài đặt. **Chưa** thử nâng cấp từ một bản đã công khai, vì chưa có bản nào |
| Hỏng mạng, hủy giữa chừng, thử lại | Có, `cargo e2e` |
| Lỗ hổng đã biết đều có quyết định | Một ngoại lệ trong `deny.toml` (RUSTSEC-2026-0724, ảnh hưởng nhỏ). Chủ dự án đồng ý khi công bố (29/12/2026, QD-20) |
| Khóa ký | Không áp dụng: chưa có tự cập nhật. Gói có mã SHA-256 và giấy chứng nhận nguồn gốc của GitHub |
| Phiên bản, mã kiểm tra, nguồn gốc | Có |
| Riêng tư, nhật ký, cách tìm lỗi | Có, `PRIVACY.md`, nút "Báo lỗi", [03](../03-van-hanh-go-loi.md) |
| Lùi về bản cũ | Cài đè gói cũ được. **Chưa** thử lùi khi bản mới đã đổi cấu trúc lịch sử; chưa có lần đổi nào |

## Xong khi
- S6-QA-05 đạt, và cả ba tiêu chí ở [08](../08-muc-tieu-ung-dung-desktop.md), mục 7 đạt **trên bản cài từ gói**.
- Không còn lỗi Nghiêm trọng hay Cao nào ảnh hưởng bản Linux trong [loi.md](../nhat-ky/loi.md).
- Đã công khai, ghi rõ chỉ hỗ trợ Omarchy.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 27/12/2026 | Gói Arch, workflow phát hành, báo bản mới, báo lỗi, thử cửa sổ thật, README cho người dùng. Gói kèm thư mục extension, vì chưa có trên Store (Q-02) | S6-OPS-01, S6-OPS-02, S6-QA-01, S6-APP-01, S6-APP-02, S6-DOC-01 |
| 28/12/2026 | Bước cài/gỡ của `release.yml` đỏ: báo "ứng dụng vẫn chạy sau khi gỡ" dù ứng dụng đã tắt. Bài thử đếm nhầm xác tiến trình do các bước trước để lại. Dựng lại được trong container cùng ảnh; sửa xong thì gói cố ý không tắt ứng dụng vẫn bị báo | S6-QA-03, L-S6-01 |
| 28/12/2026 | Ảnh chụp cho README: giao diện thật chạy trong Chromium với dữ liệu mẫu, để không lộ tài khoản hay câu đã nói | S6-DOC-01 |
| 28/12/2026 | Dựng gói tại máy bằng `packaging/arch/build.sh` và cài trên máy Omarchy đang dùng: ứng dụng chạy, ba trang chat sẵn sàng. Chưa thử cài đè và gỡ trên máy thật | S6-QA-03 |
| 29/12/2026 | Người dùng xác nhận dùng ổn định trên Omarchy | |
| 29/12/2026 | Đẩy thẻ `v0.1.0` (commit `e1d124f`): `release.yml` đạt mọi job, kể cả cài thử trên Ubuntu, Windows, macOS sạch. Bản nháp có đủ bộ cài và `SHA256SUMS` | S6-OPS-02 |
| 29/12/2026 | Công bố `v0.1.0`; tải được mà không cần đăng nhập | QD-20 |

## Tổng kết
Chưa đóng.
