# Sprint 5: nguồn và cài đặt

| | |
|---|---|
| Trạng thái | Xong mã; người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026). Chưa đóng: chưa ghi đủ 5 lượt trên từng trang, từng trình duyệt |
| Phụ thuộc | S2-DOC-01, S2-RUST-07, S2-RUST-08 |
| Chạy song song với | S3, S4 |
| Vùng mã | `ext/` (sau khi S1 nộp Store), `crates/core/src/sources.rs`, phần cửa sổ chat của `crates/engine/src/desktop/`, phần nguồn tách từ `engine.rs`, `src/features/sources/` và `src/features/settings/` (mới) |
| Câu hỏi chặn | QD-10 (danh sách trình duyệt) |

## Mục tiêu
Chọn trình duyệt và tài khoản, đổi phím, đổi ngôn ngữ, không dùng dòng lệnh. Quyết định chi tiết: [08](../08-muc-tieu-ung-dung-desktop.md), mục 2, 4 và 6.

## Không làm
Firefox, vì cách đưa âm thanh vào trang chỉ có ở Chromium. Hai tài khoản cho cùng một trang trên giao diện.

## Task

| Mã | Việc | Nghiệm thu | Trạng thái |
|---|---|---|---|
| S5-RUST-01 | Tự tìm **trình duyệt và profile** trên máy. Chỉ đọc tên, không đọc mật khẩu hay cookie | Bài thử với thư mục cấu hình giả của cả ba hệ | ☑ |
| S5-RUST-02 | Nhận đúng cửa sổ của Chrome, Chromium, Brave (L-22) | Mỗi trình duyệt mở, ẩn, đóng được cửa sổ chat | ☑ `cargo e2e opening`; Windows, macOS: `pnpm rust:chat-windows` |
| S5-RUST-03 | Nhớ nguồn theo bộ ba (trình duyệt, profile, trang), nhận ra nhau bằng mã trong địa chỉ mở trang (L-07, L-08) | Cùng trang ở hai profile: lệnh tới đúng cái đã chọn; chương trình khác giả làm extension thì bị từ chối | ☑ `cargo e2e restarts`. Người dùng khác trên cùng máy vẫn đọc được mã từ dòng lệnh |
| S5-RUST-04 | Bốn trạng thái nguồn, một chính một dự phòng. Phân biệt "chưa đăng nhập" với "trang đổi giao diện" | | ☑ `cargo e2e words`; Claude và Grok thật, chưa đăng nhập, đều báo đúng |
| S5-RUST-05 | Tự mở trang khi nhấn phím mà trang đang đóng | Không mất lời nói trong lúc trang đang mở | ☑ |
| S5-RUST-06 | Làm mới trang chat khi rảnh nếu đã mở quá lâu (L-12). Đo RAM của các cửa sổ chat ẩn | Không làm mới giữa lượt nói; số đo ghi vào [05](../05-so-do-do-tre.md) | ☑ Làm mới sau 12 giờ, chỉ khi rảnh; thêm 45–170 MB mỗi trang, đo khi chưa đăng nhập |
| S5-EXT-01 | Từ khóa nhận nút gửi từ ứng dụng sang extension (L-11). Trang dùng ngôn ngữ chưa hỗ trợ thì nói rõ (L-23) | Không nới lỏng `danger()`, `stopBtn()`, `find()`; từ khóa sai không làm bấm nhầm nút gửi | ☑ `cargo e2e words`. Chín ngôn ngữ mới dịch theo từ điển, chưa đối chiếu trang thật nào |
| S5-UI-01 | Màn hình "Bạn đang dùng Claude ở đâu?", trình duyệt và profile chung một danh sách; dẫn cài extension vào đúng profile đã chọn | | ☑ trừ nút cài, đợi địa chỉ trên Store (Q-02), giao S6 |
| S5-UI-02 | Màn hình đầu nói rõ, và người dùng phải đồng ý: giọng nói được gửi tới trang chat, nhà cung cấp có thể hạn chế tài khoản dùng kiểu này (RR-08) | Chưa đồng ý thì không mở micro | ☑ |
| S5-UI-03 | Bốn mục cài đặt: Nguồn, Phím và micro, Chung, Lịch sử | Đủ tiếng Việt và tiếng Anh, dùng được bằng bàn phím | ☑ `cargo e2e mic`, `cargo e2e --app keys` |

Mục "Phím" cần cách kiểm phím của S3, mục "Lịch sử" cần màn hình của S4. Hai phần đó chưa xong thì làm các mục khác trước.

## Ba hệ điều hành

| Phần | Linux (Omarchy) | Windows | macOS |
|---|---|---|---|
| Tìm trình duyệt, profile | `~/.config` | Registry, `LOCALAPPDATA` | `/Applications`, `Application Support` |
| Trình duyệt | Chrome, Chromium, Brave | Thêm Edge | Chrome, Brave, Edge |
| Mở và ẩn cửa sổ chat | Hyprland, đã chạy với Chrome | Ra ngoài màn hình, bỏ khỏi taskbar. Đã chạy với Chrome, Edge trên máy của CI | Thu nhỏ, cần quyền Trợ năng. Như Windows |

Cửa sổ chat trên Windows, macOS đã thử với trình duyệt thật trên máy của CI (`pnpm rust:chat-windows`). Với trang chat thật: Windows 11 đã chạy ([S7](sprint-7-windows-va-macos.md)), macOS chưa thử.

## Xong khi
- Từ máy Omarchy chưa cấu hình gì tới câu nói đầu tiên mà không dùng dòng lệnh.
- Mỗi trình duyệt đạt 5/5 lượt trên từng trang thật, trên Linux.
- Không còn câu nào chỉ có một ngôn ngữ.
- Windows, macOS: đã viết đủ bảng trên, CI đạt.

## Giao cho sprint khác
- **S6:** nút cài extension trên dòng báo "chưa cài tiện ích" (`noExtension`), mở trang Store trong đúng trình duyệt và profile đó. Danh sách trình duyệt đã thử: Chrome, Chromium, Brave.
- **S6-OPS-02:** CI thử bản không có LTO cho nhanh. Gói cài dựng xong thì phải chạy `cargo e2e --exe` với chính tệp trong gói.
- **S6-QA-02:** khi kiểm trang thật mỗi ngày, thử cả L-S5-01.
- **S7:** thử cửa sổ chat trên Windows, macOS với trang thật. Con trỏ rời ô đang gõ 40–70 ms trên Windows, tới hơn một giây trên máy macOS chậm: xem ngoài đời có làm mất chữ đang gõ không. Gemini trên Windows (L-S5-06).

## Nhật ký

| Ngày | Việc | Mã |
|---|---|---|
| 27/12/2026 | Nút thoát trong cửa sổ, nhắc giữ phím ba lần rồi thôi hẳn. Rút ngắn CI, xem [07](../07-nhat-ky-cai-tien.md) | L-S2-03, L-S3-04 |
| 27/12/2026 | Cửa sổ chat trên Windows và macOS: đo trước trên máy của CI, rồi mới viết, rồi thử với Chrome và Edge thật ở đó | S5-RUST-02, RR-02 |
| 27/12/2026 | Chọn micro, vị trí khung nổi, ô nói thử. Micro đã chọn mà rút ra thì dùng micro mặc định và nói rõ, thay vì không nghe được gì | S5-UI-03 |
| 27/12/2026 | Một lượt `keys` hỏng trong ba lần chạy, không coi là chập chờn mà lần tới gốc: ra hai lỗi cũ về câu đã hủy | L-S5-04, L-S5-05 |
| 27/12/2026 | Extension 0.28.0: mã ghép cặp, từ khóa từ ứng dụng, báo cần đăng nhập, làm mới trang cũ, chèn ít im lặng hơn khi trang đứng | S5-RUST-03, S5-RUST-04, S5-RUST-06, S5-EXT-01, L-S2-05 |
| 27/12/2026 | Mở bốn trang thật bằng profile trống, chưa đăng nhập: Claude xóa sạch `sessionStorage` nên extension bỏ rơi trang. Sửa bằng cách nhớ tab ở `background.js` | S5-RUST-03 |
| 27/12/2026 | Đổi cài đặt là dùng được ngay, không chạy lại engine: giao diện ghi tệp rồi gửi `applySettings`, engine đọc lại tệp | S5-UI-03 |
| 27/12/2026 | Mở cửa sổ chat bằng quy tắc cửa sổ có tên của Hyprland, tắt ngay sau khi cửa sổ hiện. Thử: focus không rời ô đang gõ lần nào. Có vậy mới dám mở trang giữa lúc người dùng đang nói | S5-RUST-02, S5-RUST-05, L-S2-01 |
| 27/12/2026 | Các trang cho một lượt được chọn **muộn**: chưa trang nào dùng được thì cứ thu tiếng trước | S5-RUST-05 |
| 27/12/2026 | Tìm trình duyệt và profile cho cả ba hệ, thử được cả ba trên một máy nhờ tách chỗ để tệp ra khỏi cách tìm | S5-RUST-01 |
| 28/12/2026 | Lặp lại được L-S5-01: ChatGPT chưa đăng nhập hết lượt dùng thử thì bật hộp đăng nhập. Người dùng quyết: chỉ báo cần đăng nhập, không tự xử lý | L-S5-01 |
| 28/12/2026 | Chưa đăng nhập thì báo ngay, kể cả trang cho đọc thử. Đã thử trên bốn trang đã đăng nhập: không trang nào bị chặn nhầm | QD-17, L-S5-02 |

## Tổng kết
Mọi task đã xong mã. **Chưa đóng**, vì còn một điều kiện chỉ người dùng làm được: nói 5 lượt trên từng trang chat thật đã đăng nhập, với extension 0.28.0.

- **Đã thử với trang thật:** Gemini, chưa đăng nhập, 6/6 lượt đủ câu. Claude và Grok chưa đăng nhập thì báo đúng là cần đăng nhập.
- **Chưa thử:** Claude, Grok, ChatGPT đã đăng nhập; trang chat thật trên Windows, macOS; micro thật thứ hai; máy nhiều màn hình.
- **Lỗi còn mở:** L-S5-01 (ChatGPT chưa đăng nhập), L-S5-02 (Gemini chậm ở lượt đầu), L-S5-03 (bộ thử, chưa rõ nguyên nhân), L-S5-06 (Gemini trên Windows).
- **Bổ sung 29/12/2026:** người dùng xác nhận dùng ổn định trên Omarchy và Windows (29/12/2026), không kèm số lượt từng trang. Grok và ChatGPT đã chạy trên Windows 11 (PR #28).
- **Rút ra:** sprint này tách thành năm PR, mỗi PR chạy cả CI hai lần. Từ sprint 6, mỗi sprint một PR.
