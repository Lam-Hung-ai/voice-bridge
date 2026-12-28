# Cho người phát triển

Hướng dẫn cho người dùng: [README](../README.vi.md). Trang này: chạy từ mã nguồn, với engine trong tmux hoặc trong ứng dụng desktop.

## Bắt đầu
Lần đầu: làm theo [03-van-hanh-go-loi.md](03-van-hanh-go-loi.md), mục 1. Sau đó:

```bash
./start.sh        # dựng vbctl rồi mở tmux "voice-bridge": tab server (Ctrl+C là tắt hẳn), tab test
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
`voice_bridge.py` và `daemon.py` là bản đầu tiên, giữ lại để quay về khi cần và để đối chiếu. Cùng lệnh, cùng socket với `vbctl`, nhưng đưa âm thanh qua micro ảo. Cách quay về: [03-van-hanh-go-loi.md](03-van-hanh-go-loi.md), mục 1.

## Nên biết
- **Đừng tắt Developer mode** của Chrome, tiện ích sẽ bị vô hiệu.
- Không gửi tin nhắn nào, không đụng tab chat bạn đang dùng.
- Vài lượt đầu trên mỗi trang chậm hơn vì đang học thời gian chờ.
- Âm thanh được gửi tới nhà cung cấp trang chat. Không dùng cho nội dung mật. Rủi ro điều khoản: [06-khao-sat.md](06-khao-sat.md), mục 5.

## Ứng dụng desktop
Cần [mise](https://mise.jdx.dev), rustup và [thư viện hệ thống của Tauri](https://v2.tauri.app/start/prerequisites/).

```bash
mise trust && mise install && pnpm install
pnpm tauri dev    # chạy ứng dụng
pnpm verify       # mọi kiểm tra, giống CI
```

Chi tiết: [09-khung-ung-dung-desktop.md](09-khung-ung-dung-desktop.md).

## Dựng gói cài
```bash
packaging/arch/build.sh            # gói Arch từ commit hiện tại, ra target/arch
packaging/arch/build.sh v0.2.0     # từ một thẻ hay commit khác
```
Gói `.deb` cho Ubuntu GNOME dựng trên Ubuntu 22.04 (bản cũ nhất còn hỗ trợ) bằng `packaging/ubuntu/build.sh`. Thử tiện ích và cả đường ống trên một Ubuntu GNOME sạch trong container:
```bash
gnome/build.sh target/gnome
gnome/test/in-docker.sh 22.04 <tệp .deb> target/gnome   # hoặc 24.04, 26.04
```

Bản phát hành **không dựng tay**: đẩy thẻ `v<phiên bản>` lên `main`, `.github/workflows/release.yml` dựng từ đúng commit đó gói Arch, gói `.deb` cho Ubuntu, bộ cài Windows (x64, ARM64), macOS (universal) và tệp zip của tiện ích, cài từng thứ lên máy sạch đúng kiến trúc, thử cả đường ống, rồi để sẵn một bản nháp ở trang Releases, lời hướng dẫn lấy từ `packaging/release-notes.md`. Muốn chỉ dựng để thử thì chạy tay workflow đó (**Run workflow**) rồi tải artifact. Chủ dự án đọc lại và tự bấm công bố. Số phiên bản ghi ở `Cargo.toml` và `packaging/arch/PKGBUILD`; hai nơi khác nhau thì không dựng.

Tài liệu khác: [mục lục](README.md). Agent đọc [AGENTS.md](../AGENTS.md).
