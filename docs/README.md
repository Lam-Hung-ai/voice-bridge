# Tài liệu Voice bridge

| Bạn muốn | Đọc |
|---|---|
| Hiểu hệ thống trong 10 phút | [01-thiet-ke-tong-the.md](01-thiet-ke-tong-the.md) |
| Chạy từ mã nguồn, dựng gói cài, phát hành | [13-cho-nguoi-phat-trien.md](13-cho-nguoi-phat-trien.md) |
| Người không biết mã thử bản Windows, macOS | [14-thu-tren-windows-macos.md](14-thu-tren-windows-macos.md) |
| Sửa mã | [02-thiet-ke-chi-tiet.md](02-thiet-ke-chi-tiet.md), rồi mục 7 của [04-kinh-nghiem.md](04-kinh-nghiem.md) |
| Cài đặt, xử lý sự cố, thêm trang mới | [03-van-hanh-go-loi.md](03-van-hanh-go-loi.md) |
| Biết vì sao làm vậy, tránh lỗi cũ | [04-kinh-nghiem.md](04-kinh-nghiem.md) |
| Sửa đường âm thanh, từ bị lặp, Chrome lên bản mới | [11-dut-tu-va-bo-dem-chromium.md](11-dut-tu-va-bo-dem-chromium.md) |
| Số đo độ trễ và việc nên làm tiếp | [05-so-do-do-tre.md](05-so-do-do-tre.md) |
| Mỗi bản đã cải thiện gì, trước và sau | [07-nhat-ky-cai-tien.md](07-nhat-ky-cai-tien.md) |
| Mục tiêu ứng dụng desktop, các quyết định đã chốt | [08-muc-tieu-ung-dung-desktop.md](08-muc-tieu-ung-dung-desktop.md) |
| Kế hoạch tổng quan, sprint nào giữ phần mã nào, ba hệ điều hành | [10-ke-hoach-sprint.md](10-ke-hoach-sprint.md) |
| Việc cụ thể của một sprint | [sprints/](sprints/) |
| Lỗi đang mở, báo lỗi cho sprint khác, quyết định, rủi ro | [nhat-ky/](nhat-ky/README.md) |
| Nộp extension lên Chrome Web Store | [12-cua-hang-chrome.md](12-cua-hang-chrome.md) |
| Chạy, sửa, kiểm tra ứng dụng desktop | [09-khung-ung-dung-desktop.md](09-khung-ung-dung-desktop.md) |
| Chuẩn kỹ thuật Tauri 2 đầy đủ mà mục trên áp dụng | [TAURI2_PRODUCTION_ENGINEERING_GUIDE.md](TAURI2_PRODUCTION_ENGINEERING_GUIDE.md) |
| Các dự án tương tự, rủi ro điều khoản | [06-khao-sat.md](06-khao-sat.md) |

Agent: bắt đầu từ [`../AGENTS.md`](../AGENTS.md).

**Bản chính là Rust.** Trong tài liệu, `vbctl` là `target/release/vbctl`. `daemon.py` và `voice_bridge.py` là bản dự phòng, để quay về và đối chiếu; chỗ nào nói riêng về chúng đều ghi rõ. Tài liệu 04, 05 và 07 ghi theo thời điểm, nên các mục cũ vẫn nhắc tên bản Python.

**Giữ tài liệu đúng:** đổi hằng số, giao thức hay luồng thì sửa tài liệu 02 trong cùng lần sửa. Gặp lỗi mất công tìm thì thêm vào tài liệu 04, kể cả giả thuyết sai. Có số đo mới thì thêm vào 05, ghi rõ phiên bản và điều kiện đo. Mỗi bản mới thêm một mục vào 07.
