# webstt

Giữ `F9`, nói, nhả phím: chữ hiện ở con trỏ, trong bất kỳ ứng dụng nào. Nguồn nhận dạng là nút đọc chính tả của Claude, Grok, ChatGPT, Gemini đã đăng nhập trong Chrome. Không dùng API, không tốn phí API.

Viết bằng Rust. Linux, PipeWire, Hyprland. Khoảng **0,6 đến 0,9 giây** từ lúc nhả phím tới lúc có chữ với Claude và Grok, 1,2 đến 1,6 giây với ChatGPT và Gemini.

## Bắt đầu
Lần đầu: làm theo [docs/03-van-hanh-go-loi.md](docs/03-van-hanh-go-loi.md), mục 1. Sau đó:

```bash
./start.sh        # dựng vbctl rồi mở tmux "webstt": tab server (Ctrl+C là tắt hẳn), tab test
```

## Lệnh hay dùng
```bash
alias vbctl=$PWD/target/release/vbctl

vbctl status             # trang nào sẵn sàng
vbctl retry [trang]      # phát lại lượt vừa nói, khỏi nói lại
vbctl file mau.m4a grok  # thử bằng file
vbctl history            # các câu đã nói; history retry <mã>: thử lại một câu
vbctl stats              # độ trễ thực tế
vbctl inspect <trang>    # trang có nút gì
vbctl close              # đóng các cửa sổ chat ẩn
vbctl                    # toàn bộ lệnh
```

## Bản Python: dự phòng
`webstt.py` và `daemon.py` là bản đầu tiên, giữ lại để quay về khi cần và để đối chiếu. Cùng lệnh, cùng socket với `vbctl`, nhưng đưa âm thanh qua micro ảo. Cách quay về: [docs/03-van-hanh-go-loi.md](docs/03-van-hanh-go-loi.md), mục 1.

## Nên biết
- **Đừng tắt Developer mode** của Chrome, tiện ích sẽ bị vô hiệu.
- Không gửi tin nhắn nào, không đụng tab chat bạn đang dùng.
- Vài lượt đầu trên mỗi trang chậm hơn vì đang học thời gian chờ.
- Âm thanh được gửi tới nhà cung cấp trang chat. Không dùng cho nội dung mật. Rủi ro điều khoản: [docs/06-khao-sat.md](docs/06-khao-sat.md), mục 5.

## Ứng dụng desktop (đang làm)
Bản Tauri 2 cho mọi người dùng: tự nghe phím, có khung nổi và lịch sử; chưa có màn hình cài đặt. Cần [mise](https://mise.jdx.dev), rustup và [thư viện hệ thống của Tauri](https://v2.tauri.app/start/prerequisites/).

```bash
mise trust && mise install && pnpm install
pnpm tauri dev    # chạy ứng dụng
pnpm verify       # mọi kiểm tra, giống CI
```

Chi tiết: [docs/09-khung-ung-dung-desktop.md](docs/09-khung-ung-dung-desktop.md).

## Tài liệu
[docs/](docs/README.md): thiết kế tổng thể, chi tiết, vận hành, kinh nghiệm, số đo. Agent đọc [AGENTS.md](AGENTS.md).

## Giấy phép
[MIT](LICENSE).
