# Sprint 6: phát hành bản Linux

| | |
|---|---|
| Trạng thái | Đang làm |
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
| S6-OPS-02 | CI dựng gói từ đúng commit phát hành, kèm mã kiểm tra tệp (L-24) | Không dựng tay trên máy ai | ☑ Chưa đẩy thẻ phát hành nào nên bước tạo bản nháp chưa chạy lần nào |
| S6-QA-01 | Thử tự động trên cửa sổ thật. Phần điều khiển chỉ có trong bản thử (L-24) | Bản phát hành không chứa nó | ☑ `pnpm test:native`. Không dùng WebdriverIO, xem [09](../09-khung-ung-dung-desktop.md), mục 7 |
| S6-APP-01 | Báo có bản mới: mỗi ngày hỏi GitHub một lần, tắt được, không gửi gì về người dùng (L-25) | Mất mạng thì im lặng | ☑ |
| S6-APP-02 | Nút "Báo lỗi": gom phiên bản, tình trạng nguồn, nhật ký; cho xem trước rồi mới gửi | Không có nội dung nói, tên hay email tài khoản | ☑ |
| S6-QA-02 | Kiểm bốn trang thật mỗi ngày trên máy của người dùng, báo sớm khi trang đổi giao diện (RR-06) | Không gửi tin nhắn, không chen vào lúc họ đang nói | ☐ |
| S6-QA-03 | Cài mới, nâng cấp từ bản trước, gỡ trên máy Omarchy sạch. Gỡ thì dọn phím đã gán, cửa sổ ẩn, màn hình ảo; hỏi trước khi xóa lịch sử | Lịch sử còn nguyên sau khi nâng cấp | ☐ |
| S6-DOC-01 | Hướng dẫn cho người dùng, Việt và Anh, ghi rõ phiên bản Omarchy và trình duyệt đã thử | README hiện viết cho người phát triển | ☑ Thêm ảnh chụp trước khi công khai |
| S6-QA-04 | Rà danh sách trước phát hành trong [hướng dẫn Tauri](../TAURI2_PRODUCTION_ENGINEERING_GUIDE.md), mục 17.2 | Mục nào không áp dụng thì ghi lý do | ☐ |
| S6-QA-05 | Một người dùng Omarchy chưa biết dự án tự cài | Nói được câu đầu trong 5 phút, không dùng dòng lệnh | ☐ |

## Xong khi
- S6-QA-05 đạt, và cả ba tiêu chí ở [08](../08-muc-tieu-ung-dung-desktop.md), mục 7 đạt **trên bản cài từ gói**.
- Không còn lỗi Nghiêm trọng hay Cao nào ảnh hưởng bản Linux trong [loi.md](../nhat-ky/loi.md).
- Đã công khai, ghi rõ chỉ hỗ trợ Omarchy.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 27/12/2026 | Gói Arch, workflow phát hành, báo bản mới, báo lỗi, thử cửa sổ thật, README cho người dùng. Gói kèm thư mục extension, vì chưa có trên Store (Q-02) | S6-OPS-01, S6-OPS-02, S6-QA-01, S6-APP-01, S6-APP-02, S6-DOC-01 |

## Tổng kết
Chưa đóng.
