# Sprint 3: phím và khung nổi

| | |
|---|---|
| Trạng thái | Đã vào `main`; người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026). Chưa đóng: còn thử lại L-S3-01 tới L-S3-05, và CI macOS trên `main` chưa chạy được. Cho máy ngủ thật vẫn chưa thử |
| Phụ thuộc | S2-DOC-01, S2-RUST-07 |
| Chạy song song với | S4, S5 |
| Vùng mã | `talk_key.rs`, `shortcut.rs`, `paste.rs` trong `crates/core`; `dictation.rs`, `notifier.rs` và phần phím, clipboard của `crates/engine/src/desktop/`; `crates/native`; `src/features/overlay/`, `src-tauri/src/overlay.rs` |
| Câu hỏi chặn | Không |

## Mục tiêu
Giữ để nói, chạm hai lần để rảnh tay, `Esc` để hủy, khung sóng âm. Quyết định chi tiết: [08](../08-muc-tieu-ung-dung-desktop.md), mục 5.

## Không làm
Màn hình đổi phím (S5); sprint này chỉ đọc phím từ cài đặt. Trạng thái "Đang mở Claude…" có sẵn trên khung nổi, nhưng tự mở trang là việc của S5.

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S3-RUST-01 | **Thử trước tiên** (L-15): ứng dụng tự gán phím trên Hyprland lúc chạy bằng `hyprctl eval`, gán lại mỗi khi cấu hình nạp lại, biết khi phím đã có người dùng. Không ổn thì giữ cách gọi `vbctl` | Ghi kết quả vào [04](../04-kinh-nghiem.md), đóng RR-03 | ☑ Tự gán được phím. Kết quả: [04](../04-kinh-nghiem.md), mục "Phím trên Hyprland" |
| S3-RUST-02 | Máy trạng thái phím trong `crates/core`: giữ, chạm hai lần, chạm nhầm, hủy, hoàn tác, chống rung 30 ms, đợi 50 ms sau khi nhả | Bài thử thuần, chạy trên cả ba hệ, không cần bàn phím thật | ☑ `talk_key.rs`, 13 bài thử, có bài duyệt 3,2 triệu chuỗi |
| S3-RUST-03 | Nguồn phím cho từng hệ điều hành. Nhấn và nhả vào một hàng đợi, kèm thời điểm phím thật sự đổi | Chạm cực nhanh, nhả trước nhấn: micro đóng | ☑ Linux: `cargo e2e keys`. Windows, macOS: qua bài thử đơn vị |
| S3-RUST-04 | Mất nguồn phím khi đang thu thì dừng thu, và vẫn nhận dạng câu đó | Có bài thử | ☑ `losing_the_keyboard_ends_the_turn_and_keeps_the_words` |
| S3-RUST-05 | Khóa màn hình hoặc máy sắp ngủ: dừng thu, nhận dạng, để chữ ở clipboard, không dán (L-21) | Máy thức dậy thì lượt nói đầu tiên chạy được | ☑ phần khóa màn hình; phần ngủ mới thử với logind giả, **chưa cho máy ngủ thật** |
| S3-RUST-06 | Dán chữ: biết chắc ứng dụng đích đã đọc clipboard rồi mới trả lại nội dung cũ, giữ đủ định dạng (L-03, L-S1-02). Windows, macOS theo `paste_tx` của Handy; Linux họ chưa có, phải tự làm ([09](../09-khung-ung-dung-desktop.md), mục 8) | `cargo e2e paste` có ca ứng dụng đọc chậm | ☑ `cargo e2e paste`: ứng dụng bận tới 1,5 giây |
| S3-APP-01 | Cửa sổ khung nổi: không nhận bàn phím, không chiếm focus; sửa lỗi bóng mờ (L-09) | Hiện và ẩn 50 lần, cửa sổ đang dùng không đổi | ☑ `cargo e2e --app keys`: 50 lần, 100/100 lần xem đúng cửa sổ |
| S3-UI-01 | Sáu trạng thái của khung nổi, sóng âm theo giọng thật, nút Thử lại và Hoàn tác | Sóng chỉ nhảy khi micro thật sự có tiếng | ☑ `Overlay.test.tsx`; đã xem từng trạng thái bằng mắt |

## Ba hệ điều hành

| Phần | Linux (Omarchy) | Windows | macOS |
|---|---|---|---|
| Phím | Giao thức `hyprland_global_shortcuts_v1` | `handy-keys` | `handy-keys`; chưa có quyền Trợ năng thì nói rõ và tự nhận khi được cấp. Đang mở ô mật khẩu thì báo phím bị chặn |
| Phím không dùng được | Nói rõ ai đang giữ; dùng `vbctl toggle` hoặc khay | "Nói rảnh tay / Dừng" ở khay | Như Windows |
| Dán chữ | Tự làm chủ clipboard, đợi có người đọc | Giữ chữ trên clipboard 2 giây rồi trả nội dung cũ. Cửa sổ chạy quyền quản trị thì không dán, để chữ ở clipboard | Như Windows, với `Cmd+V` |
| Khung nổi | `gtk-layer-shell` | Cửa sổ luôn trên cùng, không nhận focus | Bảng nổi không kích hoạt ứng dụng |
| Biết máy khóa | Hỏi Hyprland mỗi 0,5 giây khi đang nghe | Hỏi trạng thái phiên, cùng nhịp | Hỏi từ điển phiên, cùng nhịp |
| Biết máy ngủ | `logind`, xin hoãn tối đa 4 giây | Lúc thức dậy, thấy đồng hồ nhảy | Như Windows |

Cột Windows đã dùng thật trên Windows 11 từ 28/12/2026 ([S7](sprint-7-windows-va-macos.md)). Cột macOS **chưa ai chạy thật**: mới biên dịch, lint, và bài thử đơn vị trên máy của CI.

## Xong khi
- Qua tiêu chí "micro" và "dán nhầm" ở [08](../08-muc-tieu-ung-dung-desktop.md), mục 7, trên Linux.
- L-01, L-03, L-09, L-15, L-21 có bài thử.
- Người dùng dùng thay F9 cũ một ngày.
- Windows, macOS: đã viết đủ bảng trên, CI đạt.

## Giao cho sprint khác
- **S4:** hai nút Thử lại và Hoàn tác đều gửi `talk` với `again`; engine giữ câu đó ở `Dictation::kept`, chỉ trong RAM và chỉ một câu. Thay chỗ đó bằng kho lịch sử là đủ.
- **S5:** `Shortcut` (`crates/core/src/shortcut.rs`) kiểm tổ hợp hợp lệ; `talkKey.status` trong trạng thái engine cho biết phím dùng được không, `taken` kèm tên bên đang giữ. Đổi phím phải dựng lại `KeyWatch`; nay chỉ đọc cài đặt lúc khởi động. Khung nổi có sẵn `openingPage`, đặt qua `Engine::show`.

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 27/12/2026 | Thử gán phím lúc chạy trong Hyprland lồng nhau: được. Đóng RR-03, bỏ `ashpd` | S3-RUST-01, QD-S3-01 |
| 27/12/2026 | `vbctl press`, `release` không còn tự dán: gửi cạnh phím vào cùng hàng đợi với phím thật. `start`, `stop` giữ nguyên cho bản `vbctl` cũ | S3-RUST-03, TD-S3-01 |
| 27/12/2026 | Bài thử ứng dụng đọc chậm bắt được lỗi của chính cách mượn từ Handy: Chromium dò clipboard trước rồi mới đọc thật | S3-RUST-06, L-S3-01 |
| 27/12/2026 | Lặp lại được lỗi khung nổi mờ, bằng `WEBKIT_DISABLE_DMABUF_RENDERER=1` | S3-APP-01, L-09 |
| 27/12/2026 | Bài thử khung nổi bắt được: cú chạm đã bỏ vẫn hiện "Đang chuyển thành chữ"; ứng dụng bị bảo tắt thì không trả phím | S3-APP-01 |
| 29/12/2026 | Người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026) | |

## Tổng kết
Chưa đóng.
