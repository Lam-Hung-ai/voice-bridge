# Sprint 8: phát hành Windows, macOS

| | |
|---|---|
| Trạng thái | Làm trước phần bộ cài theo yêu cầu người dùng (QD-18); phần còn lại để sau |
| Phụ thuộc | S6, S7. Hệ nào xong S7 thì phát hành hệ đó trước được |
| Vùng mã | `.github/workflows/`, phần gói cài của `src-tauri/tauri.conf.json` |
| Câu hỏi chặn | Q-04, Q-05 |

## Mục tiêu
Công khai bản Windows và macOS, tự cập nhật.

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S8-OPS-01 | Tự cập nhật có chữ ký. Khóa ký do người dùng giữ, không nằm trong kho mã | Chữ ký sai thì từ chối cài | ☐ |
| S8-WIN-01 | Bộ cài Windows x64 và ARM64 | Cài trên máy sạch của CI, ứng dụng và tiện ích nối được, cả đường ống đạt | ☑ |
| S8-WIN-02 | Ký số: xin [SignPath Foundation](https://signpath.org/terms) (miễn phí cho mã nguồn mở, đòi kho không có thành phần đóng). [Dịch vụ ký của Microsoft](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options) chỉ nhận cá nhân ở Mỹ và Canada. Dù ký, Windows vẫn có thể cảnh báo trong thời gian đầu | | ☐ |
| S8-MAC-01 | Gói `.dmg`, ký và công chứng với Apple | Mở được trên máy Mac lạ mà không bị chặn | ☐ chờ Q-05. Đã có `.dmg` universal ký tạm, người dùng phải tự cho phép mở |
| S8-EXT-01 | Extension chuyển sang niêm yết công khai | | ☐ |
| S8-DOC-01 | Trang giới thiệu, Việt và Anh | | ☐ |

## Xong khi
Trên từng hệ được công khai: đã thử cài mới, nâng cấp và gỡ trên máy thật.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 28/12/2026 | `release.yml` dựng bộ cài Windows x64, ARM64 và `.dmg` universal, thử trên bốn máy sạch của CI. Thay cho `preview.yml`. Chưa ai dùng trên máy thật | S8-WIN-01 |
| 29/12/2026 | Bản Windows đã được chủ dự án dùng thật trên Windows 11 (PR #28, S7). Chưa ghi lần nào thử bộ cài trên máy thật | S8-WIN-01 |
| 29/12/2026 | `v0.1.0` công bố kèm bộ cài Windows x64, ARM64 và `.dmg` universal, chưa ký số | QD-20 |

## Tổng kết
Chưa đóng.
