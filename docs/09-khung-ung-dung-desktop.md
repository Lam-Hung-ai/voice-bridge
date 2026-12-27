# Khung ứng dụng desktop

Cách chạy, cấu trúc và kiểm tra của ứng dụng Tauri. Làm **cái gì** và vì sao: [08](08-muc-tieu-ung-dung-desktop.md). Chuẩn kỹ thuật đầy đủ: [TAURI2_PRODUCTION_ENGINEERING_GUIDE.md](TAURI2_PRODUCTION_ENGINEERING_GUIDE.md); khung này làm theo mục 16.1 "Giai đoạn khởi tạo" của tài liệu đó.

**Hiện có:** một cửa sổ hỏi engine (`vbctl serve`) xem server, tiện ích và từng trang chat có sẵn sàng không. Đây là tính năng thật đầu tiên đi hết đường: giao diện → Rust → server. Chưa có khung nổi, phím tắt, lịch sử.

## 1. Lệnh

```bash
mise trust && mise install   # lần đầu: node, pnpm và công cụ kiểm tra, đúng phiên bản
pnpm install
pnpm tauri dev               # chạy ứng dụng, sửa giao diện là thấy ngay
pnpm verify                  # mọi kiểm tra, ba nhóm chạy song song
pnpm verify:front            # hoặc từng nhóm: verify:front, verify:rust, verify:security
pnpm format                  # tự định dạng
```

Ứng dụng cần engine đang chạy. `./start.sh` lo việc này; muốn chạy tay thì:

```bash
cargo build --release -p voice-bridge-engine
WEBSTT_EXT=$PWD/ext target/release/vbctl serve
cargo e2e                                    # kiểm thử cả đường ống
```

`WEBSTT_EXT` chỉ dùng khi phát triển: mã extension trên đĩa đổi thì engine bảo Chrome nạp lại.

Ứng dụng tìm server ở `WEBSTT_SOCK`, không có thì `$XDG_RUNTIME_DIR/webstt.sock`, thiếu cả biến đó thì `/run/user/<uid>/webstt.sock` (Linux). Bản Python dự phòng dùng chung socket và cổng, nên mỗi lúc chỉ chạy được một trong hai.

## 2. Cấu trúc

```
src/app/            ghép các tính năng thành màn hình
src/features/<tên>/ mỗi tính năng một thư mục, bên ngoài chỉ dùng qua index.ts
src/shared/ipc/     nơi duy nhất gọi Rust
crates/core/        logic thuần: nghe ra tiếng nói, nhịp phát, chọn trang, xử lý chữ
crates/engine/      chạy một lượt nói; lệnh vbctl. Riêng từng hệ điều hành: src/desktop/ và src/mic/
crates/e2e/         kiểm thử cả đường ống: cargo e2e
src-tauri/src/      commands.rs lệnh cho giao diện · server.rs hỏi engine · error.rs lỗi gửi ra ngoài
src-tauri/capabilities/  cửa sổ nào được gọi lệnh nào
tests/contract/     mẫu dữ liệu chung của engine, giao diện và bản Python dự phòng
tests/guardrails/   bài thử cho chính các luật lint và kiến trúc
```

Hướng phụ thuộc: `app → features → shared`, không đi ngược; `dependency-cruiser` chặn khi vi phạm. Phía Rust: `src-tauri → engine → core`; `core` không có thư viện ngoài nào.

**Thêm một hệ điều hành** là viết một kiểu có đủ `ChatWindows` và `UserDesktop` trong `crates/engine/src/desktop/` và, nếu cần, một `Mic`. Không thêm `cfg(target_os)` ở chỗ khác, trừ `config.rs`.

**Thêm một lệnh Rust** phải sửa đủ bốn chỗ, thiếu là lệnh bị từ chối lúc chạy:
1. Hàm `#[tauri::command]` trong `commands.rs`, và tên trong `generate_handler!` ở `lib.rs`.
2. Tên trong `build.rs`. Quên bước này thì **mọi** cửa sổ gọi được lệnh.
3. Quyền `allow-<tên-lệnh>` cho đúng cửa sổ trong `capabilities/`.
4. Hàm gọi ở `src/features/<tên>/`, kèm khuôn dữ liệu zod và mẫu trong `tests/contract`.

## 3. Điều luôn phải đúng

| Mã | Quy tắc | Bài thử |
|---|---|---|
| IPC-01 | Rust và giao diện hiểu dữ liệu giống nhau | `daemon_reply_becomes_the_agreed_ui_contract` và `ServerStatusPanel.test.tsx` dùng chung một tệp mẫu |
| IPC-02 | Cửa sổ không được cấp quyền thì không gọi được lệnh | `window_without_the_permission_is_refused` |
| IPC-03 | Lỗi ra giao diện chỉ có mã và câu ngắn, không kèm nội dung server gửi | `unexpected_replies_are_rejected_without_leaking_them` |
| SRV-01 | Server tắt, im lặng hay trả sai thì báo lỗi rõ trong 2 giây, không treo | `missing_server_is_reported`, `silent_server_times_out` |

Ba tiêu chí bắt buộc của sản phẩm (không mất câu, không mở micro ngầm, không dán nhầm) nằm ở [08](08-muc-tieu-ung-dung-desktop.md), mục 7; thêm vào bảng này khi có mã.

## 4. Phiên bản

| Ghim ở | Cái gì |
|---|---|
| `mise.toml` | Node, pnpm, cargo-deny, gitleaks, actionlint, zizmor |
| `rust-toolchain.toml` | Rust |
| `package.json`, `pnpm-lock.yaml` | Thư viện giao diện |
| `Cargo.toml`, `Cargo.lock` | Thư viện Rust |

Cố ý **không** dùng bản mới nhất:

| Cái gì | Đang dùng | Vì sao |
|---|---|---|
| `tauri` | 2.x | 3.0 còn là bản alpha |
| TypeScript | 6.0 | `typescript-eslint` chưa nhận bản 7 |
| Mọi gói npm | Đủ 3 ngày tuổi | `minimumReleaseAge`, tránh gói vừa bị cài mã độc |

`eslint-plugin-jsx-a11y` chưa khai báo hỗ trợ ESLint 10, nên `pnpm-workspace.yaml` cho phép riêng nó. Mẫu `bad-react.tsx` chứng minh nó vẫn bắt lỗi.

## 5. Kiểm tra

| Nhóm | Gồm |
|---|---|
| `verify:front` | tsc, ESLint, Prettier, ranh giới kiến trúc, Vitest, Vite build |
| `verify:rust` | rustfmt, Clippy, cargo test, và `rust:portable`: kiểm tra kiểu, lint cho Windows và macOS |
| `verify:security` | cargo-deny, pnpm audit, gitleaks, actionlint, zizmor |

`.github/workflows/quality.yml` chạy đúng ba lệnh này, và thêm hai việc. Việc `quality-gate` chỉ đạt khi cả năm đạt; nó là điều kiện gộp trên GitHub.

| Việc chỉ có ở CI | Gồm |
|---|---|
| `native` | `pnpm rust:native` trên máy Windows và macOS của GitHub: Clippy và bài thử đơn vị cho lõi, engine, vỏ Tauri. Chưa phải là đã chạy ứng dụng |
| `e2e` | `cargo e2e` với Chromium và PipeWire thật trên `ubuntu-26.04`, chia ba máy. Thêm nhóm thử mới thì phải thêm vào danh sách `groups` ở đó |

SonarCloud chạy riêng, ngoài ba nhóm trên, và không quét `tests/guardrails/fixtures` vì đó là mã cố tình viết sai (`.sonarcloud.properties`).

`cargo-deny` chỉ báo "thư viện ngừng bảo trì" với thư viện ta khai trực tiếp, vì Tauri 2 trên Linux dựa vào bộ GTK 3 đã ngừng bảo trì và ta không thay được.

## 6. Giới hạn

- **Chỉ chạy thử trên Linux với Hyprland** (mức từng phần: [10](10-ke-hoach-sprint.md), mục 3). Mã biên dịch được cho Windows và macOS, nhưng ở đó mở cửa sổ, dán chữ và phím báo "chưa hỗ trợ".
- CI không chạy hai nhóm `hypr` và `dan`, vì cần Hyprland. Đụng tới cửa sổ hay dán chữ thì phải tự chạy trên máy.
- Chưa có thử tự động trên cửa sổ thật (WebdriverIO). Hướng dẫn xếp việc này trước lần phát hành đầu.
- Chưa cài vì chưa cần: TanStack Router và Query, Tailwind, SQLx, tracing, Knip, plugin Tauri.

## 7. Theo hướng dẫn Tauri

[TAURI2_PRODUCTION_ENGINEERING_GUIDE.md](TAURI2_PRODUCTION_ENGINEERING_GUIDE.md) là **chuẩn bắt buộc** (QD-11). "MUST" và "BẮT BUỘC" thì phải theo; "SHOULD" và "NÊN" thì theo, trừ khi có lý do ghi ở [quyết định](nhat-ky/quyet-dinh.md). Mỗi việc đọc mục 14 và mục của phần đang sửa:

| Đang làm | Mục |
|---|---|
| Giao diện React, TypeScript | 4.2, 5 |
| Rust, lỗi, tác vụ nền, plugin | 4.3, 6 |
| Lệnh giữa giao diện và Rust, sự kiện, mã lỗi | 7 |
| Lưu dữ liệu, cài đặt, lịch sử | 8 |
| Bài thử, thử trên cửa sổ thật | 10 |
| Quyền của cửa sổ, CSP, thư viện mới, dữ liệu từ ngoài vào | 11 |
| CI, tệp có thể làm yếu việc kiểm tra | 12 |
| Gói cài, ký số, cập nhật, nhật ký, quyền riêng tư | 13, 17.2 |

**Chỗ dự án cố ý làm khác**, đã có lý do:

| Hướng dẫn | Dự án | Vì sao |
|---|---|---|
| Lưu dữ liệu quan hệ: SQLx là mặc định | `rusqlite` | Hướng dẫn cũng cho phép; ít truy vấn, và Handy đã chạy ổn |
| Phím toàn hệ thống: plugin `global-shortcut` | `ashpd` trên Linux, `handy-keys` trên Windows, macOS | Cần cả lúc nhấn lẫn lúc nhả, và Wayland chỉ cho đi qua cổng hệ thống |

## 8. Tham khảo Handy

[Handy](https://github.com/cjpais/Handy) là ứng dụng đọc chính tả viết bằng Tauri 2, chạy trên Linux, Windows và macOS; bản trên máy này ở `~/code/Handy`. Đọc ở commit `cbde284e` (22/12/2026, bản 0.10.3). Đường dẫn dưới đây tính từ `src-tauri/src/` của họ.

| Việc của ta | Xem ở Handy | Lưu ý |
|---|---|---|
| S2: khay, chữ trên khay | `tray.rs`, `tray_i18n.rs` | |
| S2: chạy cùng máy, cài đặt | `autostart.rs`, `settings.rs` | |
| S3: giữ, chạm, chống rung phím | `transcription_coordinator.rs`, `shortcut/` | Chống rung 30 ms, đợi 50 ms sau khi nhả |
| S3: phím trên macOS khi đang mở ô mật khẩu | `secure_input.rs` | macOS chặn phím của mọi ứng dụng nghe ngầm; không xử lý thì phím nói chết lặng |
| S3: dán rồi trả lại clipboard | `paste_tx/` | **Chỉ có cho Windows và macOS.** Trên Linux họ vẫn chờ một khoảng cố định (`clipboard.rs`), ta phải tự làm |
| S3: khung nổi | `overlay.rs` | Linux dùng `gtk-layer-shell`. macOS dùng `tauri-nspanel` lấy thẳng từ git, mà `deny.toml` của ta cấm nguồn git |
| S3: khung nổi bị mờ (L-09) | `webkit_renderer.rs` | |
| S4: lịch sử, nâng cấp dữ liệu | `managers/history.rs` | Có bài thử mở dữ liệu của bản mới hơn |
| S6, S8: dựng và phát hành | `.github/workflows/release.yml` (gốc kho) | |

**Cách mượn:**
- Lấy cách giải trước, chép mã sau. Họ có chỗ trả lỗi bằng `String` và dùng `unsafe`; ta thì không. Hai bên khác nhau thì **theo hướng dẫn Tauri**.
- Handy theo giấy phép MIT. Chép đoạn mã nào thì ghi ngay trên đoạn đó: nguồn, commit, "Copyright (c) 2025 CJ Pais, MIT"; và đưa toàn văn giấy phép vào gói phát hành.
- Không dùng tên, logo hay hình ảnh của Handy.

## 9. Biểu tượng

Cây cầu treo với sóng giọng nói đi qua mặt cầu. Nguồn là hai tệp SVG trong `src-tauri/icons/nguon/`: `icon.svg`, và `icon-nho.svg` ít nét hơn cho cỡ 16 tới 32. Sửa nguồn rồi chạy `src-tauri/icons/nguon/dung.sh` để dựng lại mọi cỡ cho ứng dụng và extension; đừng sửa tay các tệp PNG.
