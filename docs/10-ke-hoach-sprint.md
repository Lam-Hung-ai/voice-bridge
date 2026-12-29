# Kế hoạch từ đầu đến khi công khai

Lập ngày 26/12/2026 sau khi rà toàn bộ mã, tài liệu và đọc mã Handy; sửa lớn ngày 27/12/2026 ([thay đổi](nhat-ky/thay-doi.md)). Quyết định sản phẩm: [08](08-muc-tieu-ung-dung-desktop.md). Cách chạy và kiểm tra: [09](09-khung-ung-dung-desktop.md).

Tệp này là bản tổng quan. Việc cụ thể ở [`sprints/`](sprints/), mỗi sprint một tệp. Lỗi, quyết định, rủi ro ở [`nhat-ky/`](nhat-ky/README.md), dùng chung.

**Sprint kết thúc khi đạt tiêu chí, không theo số ngày.** Bản đang dùng hằng ngày luôn chạy được.

## 1. Đường đi

| Sprint | Kết quả bạn thấy | Phụ thuộc | Trạng thái |
|---|---|---|---|
| [**S0** Chốt âm thanh](sprints/sprint-0-chot-am-thanh.md) | Một cách đưa âm thanh cho mọi hệ điều hành | | Đã đóng 29/12/2026 |
| [**S1** Lõi Rust](sprints/sprint-1-loi-rust.md) | F9 chạy bằng Rust. Extension đã nộp Store | S0 | Đang làm: còn Chrome Web Store |
| [**S2** Ứng dụng tự chạy](sprints/sprint-2-ung-dung-tu-chay.md) | Mở ứng dụng là nói được, không cần tmux | Lõi của S1 | Đã vào `main`, dùng ổn; chờ đủ tiêu chí để đóng |
| [**S3** Phím và khung nổi](sprints/sprint-3-phim-va-khung-noi.md) | Giữ để nói, chạm hai lần để rảnh tay, `Esc` để hủy, khung sóng âm | Hợp đồng chung của S2 | Đã vào `main`, dùng ổn; chờ đủ tiêu chí để đóng |
| [**S4** Không mất câu](sprints/sprint-4-khong-mat-cau.md) | Lịch sử, thử lại, khôi phục sau khi tắt đột ngột | Hợp đồng chung của S2 | Đã vào `main`, dùng ổn; chờ đủ tiêu chí để đóng |
| [**S5** Nguồn và cài đặt](sprints/sprint-5-nguon-va-cai-dat.md) | Chọn trình duyệt và tài khoản, đổi phím, đổi ngôn ngữ | Hợp đồng chung của S2 | Đã vào `main`, dùng ổn; chờ ghi đủ 5 lượt mỗi trang |
| [**S6** Phát hành bản Linux](sprints/sprint-6-phat-hanh-linux.md) | Người lạ tự cài và nói được trong 5 phút. **Công khai cho Omarchy** | S3, S4, S5, Store duyệt | Đã công bố `v0.1.0`; chờ người lạ cài thử |
| [**S7** Windows, macOS](sprints/sprint-7-windows-va-macos.md) | Chạy thật trên hai hệ này | S2 tới S5, có máy | Windows 11 đã dùng thật, ổn định; macOS chờ máy |
| [**S8** Phát hành rộng](sprints/sprint-8-phat-hanh-rong.md) | **Công khai bản Windows, macOS**, tự cập nhật | S6, S7 | `v0.1.0` có bộ cài Windows, macOS (chưa ký số); tự cập nhật, ký số để sau |
| [**S9** Ubuntu GNOME](sprints/sprint-9-ubuntu-gnome.md) | Cài `.deb` là nói được trên Ubuntu 22.04 trở lên | S2 tới S5 | Đạt trên máy sạch trong container; chờ máy thật |

```mermaid
flowchart LR
    S0 --> S1 --> S2
    S2 --> S3 & S4 & S5
    S3 & S4 & S5 --> S6
    S3 & S4 & S5 --> S7
    S6 & S7 --> S8
```

Việc có thể làm đổi kế hoạch: RR-01 (Store), RR-02 (cửa sổ ẩn trên Windows, macOS), RR-03 (phím trên Hyprland), ở [rui-ro.md](nhat-ky/rui-ro.md).

## 2. Các sprint chạy độc lập thế nào

- **Mỗi sprint một nhánh và một thư mục làm việc riêng** (`git worktree`), tách từ `main`. Mỗi sprint là **một** PR vào `main`, bên trong chia commit theo từng phần: mỗi PR chạy cả CI hai lần, tách ra là phải chờ thêm.
- **Mỗi sprint giữ một vùng mã**, ghi ở đầu tệp sprint. Chỉ sửa trong vùng của mình.
- **Lỗi nằm ở vùng của sprint khác thì báo, không tự sửa.** Cách báo và cách nhận: [loi.md](nhat-ky/loi.md).
- **Bắt đầu và trước khi mở PR**, xem lỗi đang giao cho mình trong bản mới nhất của `main`.

| Vùng mã | Sprint giữ |
|---|---|
| `ext/` | S1 tới khi nộp Store, sau đó S5 |
| `crates/e2e/`, `.github/workflows/` | S1, sau đó S6 |
| `src-tauri/`, `src/app/`, `src/shared/`, `main.rs`, `server.rs`, `config.rs` | S2 |
| Trạng thái phím; `dictation.rs`, `UserDesktop` (`desktop/hyprland/`: `user_desktop.rs`, `keys.rs`, `clipboard.rs`; `portable.rs`, `logind.rs`), `crates/native/`; `src/features/overlay/`, `src-tauri/src/overlay.rs` | S3 |
| `engine/capture.rs`, `engine/memory.rs`, `crates/engine/src/mic/`, `crates/engine/src/history/`; `src/features/history/` | S4 |
| `sources.rs`, `engine/pages.rs`, `chat_pages.rs`, `ChatWindows` (`desktop/hyprland/chat_windows.rs`, `desktop/portable/chat_windows.rs`); `src/features/sources/`, `src/features/settings/` | S5 |

**Tệp dùng chung**, sprint nào cũng có lúc phải đụng: `tests/contract/`, `engine/mod.rs`, `engine/drive.rs`, `state.rs`, `error_code.rs`, bảng chữ hai ngôn ngữ, và bốn chỗ khai báo lệnh ở [09](09-khung-ung-dung-desktop.md), mục 2. Sửa những tệp này thì tách thành PR nhỏ, đưa vào `main` trước, và ghi `TD` nếu làm đổi thứ sprint khác đang dựa vào.

**Dùng chung một máy thì phải lần lượt:**
- `cargo e2e` dùng cổng cố định, hai lần chạy cùng lúc sẽ hỏng lẫn nhau. Khi có nhiều sprint chạy song song thì gọi `flock "$XDG_RUNTIME_DIR/voice-bridge-e2e.lock" cargo e2e`.
- Trang thật chỉ có một server và một Chrome của người dùng. Mỗi lúc một sprint thử, và không thử khi họ đang nói.

## 3. Ba hệ điều hành

Ứng dụng làm cho **Linux, Windows và macOS** (QD-06). Có máy Omarchy và Windows 11, chưa có máy Mac, nên:
- **Mã viết cho cả ba ngay trong từng sprint**, không để Windows, macOS lại sau. Logic nằm ở `crates/core`; phần riêng từng hệ nằm sau hai lớp mỏng `Desktop` và `Mic`. Không thêm `cfg(target_os)` ở chỗ khác, trừ `config.rs`.
- Hệ nào chưa làm được một việc thì báo "chưa hỗ trợ", không im lặng.
- Linux phải chạy thật mới được coi là xong. Windows, macOS: biên dịch, lint và bài thử đơn vị đạt là đủ để đóng S2 tới S5; chạy thật là việc của S7.
- Trên Linux: Omarchy (Hyprland) và Ubuntu 22.04 trở lên (GNOME, QD-19). KDE, GNOME trên distro khác và Hyprland khác để sau.

| Phần | Linux (Omarchy) | Ubuntu (GNOME) | Windows | macOS |
|---|---|---|---|---|
| Thu micro | Đạt | Qua bài thử | Đạt | Qua bài thử |
| Nói chuyện giữa ứng dụng và engine | Đạt | Qua bài thử | Đạt | Qua bài thử |
| Vỏ Tauri | Đạt | Qua bài thử | Đạt | Qua bài thử |
| Mở và ẩn cửa sổ chat | Đạt | Qua bài thử | Đạt | Qua bài thử, trình duyệt thật |
| Cả đường ống (bài thử trên Windows, macOS: tệp âm thanh thay micro, trang giả) | Đạt | Qua bài thử | Đạt | Qua bài thử, trình duyệt thật |
| Dán chữ | Đạt | Qua bài thử | Đạt | Qua bài thử |
| Phím | Đạt | Qua bài thử | Đạt | Qua bài thử |
| Khung nổi, khay | Khung nổi đạt; khay chưa ghi riêng | Khung báo của tiện ích, chưa xem bằng mắt | Khung nổi đạt; khay chưa ghi riêng | Qua bài thử |
| Lịch sử | Qua bài thử | Qua bài thử | Qua bài thử | Qua bài thử |
| Màn hình cài đặt | Qua bài thử | Qua bài thử | Qua bài thử | Qua bài thử |
| Tìm trình duyệt, profile | Đạt | Qua bài thử | Đạt | Qua bài thử |

Ô **Đạt** của Omarchy và Windows dựa trên việc người dùng xác nhận dùng ổn định ngày 29/12/2026 (Windows 11); phần nào chưa được xác nhận riêng thì giữ mức cũ.

**Đạt**: đã chạy thật. **Qua bài thử**: bài thử đạt nhưng **chưa ai dùng thật**. Với Windows, macOS đó là biên dịch, lint và bài thử đơn vị trên máy của CI, ô ghi "trình duyệt thật" thì chạy thêm với Chrome và trang giả; với Omarchy là cả đường ống trong một Hyprland riêng, với Ubuntu là trong một GNOME riêng ở container, micro ảo. Sprint nào đổi mức của một ô thì sửa bảng này trong cùng PR.

## 4. Khi nào một task được coi là xong

1. Đạt cột *Nghiệm thu*, có bài thử chặn tái phát.
2. `pnpm verify` đạt; đụng tới lượt nói, dán chữ hay cửa sổ thì chạy thêm nhóm `cargo e2e` liên quan.
3. Đụng tới `ext/` hoặc đường đi của lượt nói: thử trên trang thật, ít nhất 5 lượt mỗi trang.
4. Đủ ba hệ điều hành theo mục 3.
5. Tên trong mã là tiếng Anh chuẩn; chữ trên giao diện có đủ tiếng Việt và tiếng Anh; tài liệu viết tiếng Việt với thuật ngữ tiếng Anh.
6. Tài liệu sửa trong cùng PR; đổi hành vi thì thêm mục vào [07](07-nhat-ky-cai-tien.md).
7. Lỗi, quyết định, thay đổi phát sinh đã ghi vào [`nhat-ky/`](nhat-ky/README.md).

## 5. Mở và đóng một sprint

| Lúc | Việc |
|---|---|
| Mở | Đọc tệp sprint, câu hỏi chặn, lỗi đang giao cho mình; rà [rủi ro](nhat-ky/rui-ro.md). Đổi trạng thái ở mục 1, ghi `BẮT ĐẦU` vào [dòng thời gian](nhat-ky/README.md) |
| Trong lúc làm | Đánh dấu ☑ từng task khi đạt nghiệm thu; ghi mục "Nhật ký" của tệp sprint |
| Đóng | Đạt "Xong khi"; không còn lỗi Nghiêm trọng hay Cao nào giao cho mình; thử lại các lỗi mình đã báo; viết "Tổng kết": làm được gì, đo được gì, khác kế hoạch chỗ nào, còn gì chưa thử. Ghi `KẾT THÚC` |

## 6. Thư viện dự kiến

| Việc | Chọn | Vì sao |
|---|---|---|
| Thu micro | Linux: `pw-record`. Windows, macOS: [`handy-recorder`](https://github.com/handy-computer/handy-recorder) | Trên Linux, thư viện này mất khoảng 340 ms mới có tiếng, `pw-record` 60 ms ([04](04-kinh-nghiem.md)) |
| Socket nội bộ | `interprocess` | Một cách gọi cho Unix socket và named pipe |
| WebSocket | `tokio-tungstenite` | Cùng nền Tokio với Tauri |
| Lịch sử | `rusqlite`, đóng kèm SQLite | Handy cũng dùng; ít truy vấn nên không cần SQLx. Từ Linux, `pnpm rust:portable` lint được cho Windows, macOS nhờ bỏ qua bước biên dịch SQLite (`LIBSQLITE3_SYS_USE_PKG_CONFIG`) |
| Phím và clipboard trên Linux | `wayland-client` và giao thức gốc | Có giờ của từng phím, và biết ai đọc clipboard. Không cần `ashpd`: nó chỉ bọc quanh cùng giao thức ([04](04-kinh-nghiem.md)) |
| Biết máy sắp ngủ | `zbus` | Đã có sẵn trong cây thư viện của Tauri |
| Clipboard, phím dán trên Windows, macOS | `clipboard-rs`, `enigo` | Giữ được chữ, HTML, RTF, ảnh, tệp; API an toàn |
| Phím trên Windows, macOS | [`handy-keys`](https://github.com/handy-computer/handy-keys) | MIT, có cả nhấn, nhả và chặn phím. Trên Linux nó đọc thẳng thiết bị nên đòi quyền cao, vì vậy không dùng |
| Khung nổi | Linux: thư viện C `gtk-layer-shell`, gọi qua `crates/native`. macOS: `tauri-nspanel` | Bản Rust của `gtk-layer-shell` đã ngừng bảo trì và không hợp GTK 0.19 của Tauri 2.13 |

Tauri và các plugin ghim 2.x, vì bản mới nhất là 3.0 alpha. Chỉ thêm thư viện ở sprint dùng tới nó.

## 7. Việc cần bạn làm

Câu hỏi đang chờ bạn trả lời: [quyet-dinh.md](nhat-ky/quyet-dinh.md).

| Khi nào | Việc |
|---|---|
| S0 | Nói thử 5 câu bằng F9 ở chế độ mới |
| S1 | Dùng F9 với engine Rust một ngày |
| S1 | Mở tài khoản nhà phát triển Chrome Web Store, [phí một lần](https://developer.chrome.com/docs/webstore/register.md), và tự nộp bản tôi chuẩn bị |
| S1 | Nạp lại extension một lần khi ID đổi |
| S2, S3, S4 | Dùng bản mới cả ngày, báo chỗ khó chịu |
| S5 | Đăng nhập bốn trang chat (Chrome, Chromium, Brave), nói 5 lượt mỗi trang với extension 0.28.0 |
| S6 | Nhờ một người dùng Omarchy chưa biết dự án cài thử |
| S7 | Khi có máy Windows hoặc Mac: chạy các bước thử tôi đưa, gửi lại kết quả |
| S8 | Xin SignPath, quyết định về tài khoản Apple Developer, giữ khóa ký bản cập nhật |

## 8. Mặc định tôi tự chọn, bạn đổi được

- Trình duyệt ở bản đầu: Chrome, Chromium, Brave, vì máy bạn có sẵn để thử. Edge đợi bản Windows. Firefox không làm, vì cách đưa âm thanh vào trang chỉ có ở Chromium.
- Giao diện theo ngôn ngữ hệ thống; máy không dùng tiếng Việt thì hiện tiếng Anh.
- Vẫn bỏ dấu chấm cuối câu và thêm một dấu cách, như hiện nay.
- Trang nào kém trên một hệ điều hành thì ẩn trang đó, không trì hoãn cả bản phát hành.
