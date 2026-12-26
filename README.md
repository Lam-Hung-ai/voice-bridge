# webstt

Giữ `F9`, nói, nhả phím: chữ hiện ở con trỏ, trong bất kỳ ứng dụng nào. Nguồn nhận dạng là nút đọc chính tả của Claude, Grok, ChatGPT, Gemini đã đăng nhập trong Chrome. Không dùng API, không tốn phí API.

Linux, PipeWire, Hyprland. Khoảng **0,5 đến 0,7 giây** từ lúc nhả phím tới lúc có chữ với Claude và Grok, 1 đến 1,7 giây với ChatGPT và Gemini.

## Bắt đầu
Lần đầu: làm theo [docs/03-van-hanh-go-loi.md](docs/03-van-hanh-go-loi.md), mục 1. Sau đó:

```bash
./start.sh        # tmux "webstt": tab server (Ctrl+C là tắt hẳn), tab test
```

## Lệnh hay dùng
```bash
./webstt.py status             # trang nào sẵn sàng
./webstt.py retry [trang]      # phát lại lượt vừa nói, khỏi nói lại
./webstt.py file mau.m4a grok  # thử bằng file
./webstt.py stats              # độ trễ thực tế
./webstt.py inspect <trang>    # trang có nút gì
./webstt.py close              # đóng các cửa sổ chat ẩn
./webstt.py                    # toàn bộ lệnh
```

## Nên biết
- **Đừng tắt Developer mode** của Chrome, tiện ích sẽ bị vô hiệu.
- Không gửi tin nhắn nào, không đụng tab chat bạn đang dùng.
- Vài lượt đầu trên mỗi trang chậm hơn vì đang học thời gian chờ.
- Âm thanh được gửi tới nhà cung cấp trang chat. Không dùng cho nội dung mật. Rủi ro điều khoản: [docs/06-khao-sat.md](docs/06-khao-sat.md), mục 5.

## Ứng dụng desktop (đang làm)
Bản Tauri 2 cho mọi người dùng, hiện mới có khung và màn hình trạng thái server. Cần [mise](https://mise.jdx.dev), rustup và [thư viện hệ thống của Tauri](https://v2.tauri.app/start/prerequisites/).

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
