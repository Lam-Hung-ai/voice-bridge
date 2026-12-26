# Kế hoạch từ đầu đến khi công khai

Lập ngày 26/12/2026 sau khi rà toàn bộ mã, tài liệu và đọc mã Handy. Quyết định sản phẩm: [08](08-muc-tieu-ung-dung-desktop.md). Cách chạy và kiểm tra: [09](09-khung-ung-dung-desktop.md).

**Sprint kết thúc khi đạt tiêu chí, không theo số ngày.** Mỗi sprint là một hoặc vài PR vào `main`, và bản đang dùng hằng ngày luôn chạy được.

## 1. Đường đi

| Sprint | Kết quả bạn thấy | Phụ thuộc |
|---|---|---|
| **0. Chốt âm thanh** | Một cách đưa âm thanh cho mọi hệ điều hành | |
| **1. Lõi Rust** | F9 chạy bằng Rust, không cần Python | 0 |
| **2. Phím và khung nổi** | Giữ để nói, chạm hai lần để rảnh tay, `Esc` để hủy, khung sóng âm | 1 |
| **3. Không mất câu** | Lịch sử, thử lại, khôi phục sau khi tắt đột ngột | 2 |
| **4. Nguồn và cài đặt** | Người lạ tự cài và nói được trong 5 phút. **Công khai bản Linux (Hyprland)** | 3, extension được duyệt |
| **5. Windows** (để sau) | Bản Windows đạt cùng tiêu chí | 4 |
| **6. Phát hành rộng** (để sau) | **Công khai bản Windows**, tự cập nhật | 5 |

**Mã viết tổng quát, chỉ chạy trên Linux** (người dùng quyết ngày 26/12/2026). Phần riêng của từng hệ điều hành nằm sau hai lớp mỏng: `Desktop` (cửa sổ, clipboard, phím, thông báo) và `Mic`. `pnpm rust:portable` kiểm tra kiểu và lint cho Windows và macOS ở mọi PR, nhưng **chưa chạy thử lần nào trên hai hệ đó**. KDE và GNOME cũng để sau vì cần cách ẩn cửa sổ khác Hyprland.

**Hai việc có thể làm đổi kế hoạch:**
1. **Chrome Web Store có duyệt extension không.** Không được duyệt thì người dùng phải nạp extension bằng tay. Nộp bản không niêm yết càng sớm càng tốt.
2. **Trang chat có chạy khi cửa sổ bị ẩn trên Windows không.** Chrome ở đó coi cửa sổ bị che như tab nền: [ngừng vẽ và làm chậm mã](https://chromium.googlesource.com/chromium/src/+/master/docs/windows_native_window_occlusion_tracking.md). Phải thử đầu tiên khi bắt đầu sprint 5.

## 2. Vấn đề tìm thấy khi rà soát

| # | Vấn đề | Bằng chứng | Sửa ở |
|---|---|---|---|
| 1 | Nhấn và nhả F9 gần như cùng lúc thì **micro kẹt mở**, tới 10 phút | Đo: hai lệnh gửi cùng lúc 4/4 lượt kẹt; cách nhau từ 20 ms trở lên thì 0/20 | 1, **xong** |
| 2 | Tắt server giữa chừng là **mất câu đang nói** | Bản thu chỉ nằm trong RAM | 3 |
| 3 | Clipboard cũ được trả lại sau đúng 0,4 giây, và chỉ giữ một định dạng | Đọc mã `insert()`; Handy từng gặp lỗi dán ra nội dung cũ vì hẹn giờ cố định | 2 |
| 4 | Chữ nhiều dòng dán vào terminal **có thể chạy như lệnh** | Đọc mã: ô nhập nhiều đoạn được ghép bằng dấu xuống dòng. Chưa gặp thật | 1, **xong** |
| 5 | Câu nói được in nguyên văn ra màn hình server | `deliver()`. Hiện chỉ hiện trong tmux; đóng gói thành ứng dụng thì sẽ vào nhật ký | 1, **xong** |
| 6 | Extension phải **trùng đúng phiên bản** với server | Store tự cập nhật, nên hai bên lệch nhau là bình thường | 1, **xong** |
| 7 | Chương trình khác trên máy có thể giả làm extension | Server chỉ xét tiêu đề `Origin` | 4, dùng chung mã ghép cặp với việc phân biệt profile |
| 8 | Cùng một trang mở ở hai profile thì lệnh tới cái mở sau cùng | `Daemon.owner` theo tên trang | 4 |
| 9 | Khung nổi trong suốt bị **mờ như bóng ma** trên WebKitGTK 2.54, đúng bản trên máy bạn | Handy đã gặp và có cách sửa (`webkit_renderer.rs`) | 2 |
| 10 | Bản nháp sao lưu ở `o-nhap-cu.txt` không bao giờ được xóa | Đọc mã | 3 |
| 11 | Trang chat đổi giao diện thì **mọi người hỏng cùng lúc**, sửa phải chờ Store duyệt | Từ khóa nhận nút nằm trong extension | 4 |
| 12 | Cửa sổ chat mở nhiều ngày liền có thể cũ hoặc hết đăng nhập | Chưa thử | 4 |
| 13 | CI không chạy `cargo e2e` | Cần Chrome và PipeWire | 1 |
| 14 | Bơm trong trang **chậm hơn micro ảo** khi nhả phím đúng lúc dứt lời: Claude khoảng 50–115 ms, ChatGPT 120 ms, Gemini 260–530 ms | Đo trên trang thật ([07](07-nhat-ky-cai-tien.md)) | 1, **xong**: còn ngang nhau |

## 3. Các sprint

### Sprint 0: chốt cách đưa âm thanh
- [x] Trang mở kèm micro thật trong lúc nói để Chrome không khóa âm thanh, rồi bỏ hết tiếng đó.
- [x] Nhóm thử `khoa`: không cờ autoplay, không ai bấm vào trang.
- [x] Trang thật: nhả phím đúng lúc dứt lời.
- [x] Trang thật: câu dài.
- [ ] **Giọng thật của bạn**, ít nhất 5 câu, bằng F9 ở chế độ mới.

**Xong khi** các mục trên đạt. Không đạt thì Linux quay lại micro ảo, phần còn lại của kế hoạch không đổi.

### Sprint 1: lõi Rust
Chuyển `daemon.py` và `webstt.py` sang Rust. Extension vẫn là JavaScript vì Chrome bắt buộc, giao diện vẫn là React. Bộ thử `test/run.py` ban đầu giữ bằng Python để có cái mà so; lõi đã khớp rồi mới chuyển sang Rust (`crates/e2e`).

- [x] `crates/core`: logic thuần, không mạng, không hệ điều hành.
- [x] `crates/engine` và lệnh `vbctl`, giữ nguyên giao thức socket.
- [x] Ứng dụng Tauri hỏi engine qua cùng một thư viện.
- [x] Vấn đề 1, 4, 5, 6, 14.
- [x] `test/run.py --exe target/release/vbctl` đạt mọi nhóm; ba trang thật 5/5; độ trễ trong mức cho phép.
- [x] Kiểm tra kiểu và lint cho Windows, macOS.
- [x] Chuyển bộ thử sang Rust, đủ mọi phép kiểm của `test/run.py`.
- [ ] Chạy `cargo e2e` trong CI (vấn đề 13).
- [x] Thử phần dán chữ của `vbctl`.
- [ ] Bạn dùng F9 với engine Rust một ngày, kể cả giọng thật. Đã chuyển F9 ngày 26/12/2026.
- [ ] Nộp extension lên Chrome Web Store, chế độ không niêm yết.
- [ ] Bỏ `daemon.py`, `webstt.py`, và phần micro ảo. **Đang hoãn:** người dùng muốn giữ làm dự phòng và để đối chiếu (26/12/2026); chỉ xóa khi họ yêu cầu.

**Xong khi** các mục trên xong. Độ trễ cho phép: Claude và ChatGPT không chậm hơn bản Python dùng micro ảo quá 50 ms.

### Sprint 2: phím và khung nổi
- Phím đi qua cổng `GlobalShortcuts` của hệ thống thay vì mở tiến trình mới mỗi lần bấm. Nhấn và nhả tới theo đúng thứ tự trong một kênh. Máy bạn có sẵn cổng này; thử trước, không ổn thì giữ cách gọi lệnh.
- Máy trạng thái phím: giữ, chạm hai lần, chạm nhầm, hủy, hoàn tác, chống rung 30 ms, đợi 50 ms sau khi nhả.
- Mất kết nối với nguồn phím khi đang thu thì dừng thu, và vẫn nhận dạng câu đó.
- Khung nổi: `gtk-layer-shell`, không nhận bàn phím, sóng âm theo giọng thật.
- Dán chữ: biết chắc ứng dụng đích đã đọc clipboard rồi mới trả lại nội dung cũ (cách của Handy, `paste_tx`).

**Xong khi:** qua tiêu chí "micro" và "dán nhầm" ở [08](08-muc-tieu-ung-dung-desktop.md), mục 7; vấn đề 1, 3, 9 có bài thử; bạn dùng thay F9 cũ một ngày.

### Sprint 3: không mất câu
- Ghi âm thanh ra đĩa trong lúc nói; mở lại ứng dụng thì hỏi khôi phục câu dở.
- Lịch sử SQLite: chữ 14 ngày, âm thanh 1 ngày, một lựa chọn duy nhất để đổi.
- Màn hình lịch sử: sao chép, thử lại. Câu lỗi vẫn có mặt.
- Khay hệ thống, chạy cùng máy, chỉ một bản chạy. Từ đây không cần tmux nữa.

**Xong khi:** qua tiêu chí "mất câu": trang lỗi, mất mạng, tắt Chrome, giết ứng dụng giữa lượt.

### Sprint 4: nguồn, cài đặt, công khai bản Linux
- Chọn profile bằng câu hỏi "Bạn đang dùng Claude ở đâu?", bốn trạng thái nguồn, một chính một dự phòng.
- Tự mở trang khi nhấn phím mà trang đang đóng. Phân biệt "chưa đăng nhập" với "trang đổi giao diện".
- Nhớ nguồn theo cặp (profile, trang), nhận ra nhau bằng mã trong địa chỉ mở trang.
- Từ khóa nhận nút gửi từ ứng dụng sang extension, nên sửa được mà không chờ Store.
- Làm mới trang chat khi rảnh nếu đã mở quá lâu.
- Màn hình đầu nói rõ: giọng nói được gửi tới trang chat, và nhà cung cấp có thể hạn chế tài khoản dùng kiểu này.
- Bốn mục cài đặt. Gói cài cho Arch và `.deb`.

**Xong khi:** người chưa biết dự án tự cài và nói được câu đầu trong 5 phút, không dùng dòng lệnh. Sau đó **công khai bản Linux, ghi rõ chỉ hỗ trợ Hyprland**.

### Sprint 5: Windows
- Trước hết: chạy `vbctl` trong máy ảo để xem trang chat có chạy khi cửa sổ bị ẩn không.
- Viết `Desktop` cho Windows: ẩn cửa sổ chat sao cho trang vẫn chạy.
- Đo lại độ trễ mở micro của `handy-recorder`, vì trên Linux nó quá chậm.
- Phím bằng `handy-keys`, dán chữ, khung nổi luôn trên cùng mà không nhận focus.
- Báo rõ khi cửa sổ đích chạy quyền quản trị, vì Windows chặn dán vào đó.
- Dẫn người dùng cài extension từ Store.

**Xong khi:** mỗi trang được hỗ trợ đạt 5/5 lượt trong máy ảo; cả ba tiêu chí ở [08](08-muc-tieu-ung-dung-desktop.md), mục 7 đạt trên Windows. Trang nào không chạy khi ẩn thì ghi là không hỗ trợ trên Windows.

### Sprint 6: phát hành rộng
- Bộ cài Windows, tự cập nhật có chữ ký.
- Ký số: xin [SignPath Foundation](https://signpath.org/terms) (miễn phí cho mã nguồn mở, đòi kho không có thành phần đóng). [Dịch vụ ký của Microsoft](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options) chỉ nhận cá nhân ở Mỹ và Canada. Dù ký, Windows vẫn có thể cảnh báo trong thời gian đầu.
- Trang giới thiệu, chính sách riêng tư, cách báo lỗi không kèm nội dung nói.
- Extension chuyển sang niêm yết công khai.

**Xong khi:** cài mới, nâng cấp và gỡ đều đã thử trên Windows sạch.

## 4. Thư viện dự kiến

| Việc | Chọn | Vì sao |
|---|---|---|
| Thu micro | Linux: `pw-record`. Windows, macOS: [`handy-recorder`](https://github.com/handy-computer/handy-recorder) | Trên Linux, thư viện này mất khoảng 340 ms mới có tiếng, `pw-record` 60 ms ([04](04-kinh-nghiem.md)) |
| Socket nội bộ | `interprocess` | Một cách gọi cho Unix socket và named pipe |
| WebSocket | `tokio-tungstenite` | Cùng nền Tokio với Tauri |
| Lịch sử | `rusqlite` | Handy cũng dùng; ít truy vấn nên không cần SQLx |
| Phím trên Linux | `ashpd` | Gọi cổng `GlobalShortcuts` |
| Phím trên Windows | `handy-keys` | MIT, có cả nhấn, nhả và chặn phím |
| Khung nổi trên Linux | `gtk-layer-shell` | Handy đã chạy ổn trên Hyprland |

Tauri và các plugin ghim 2.x, vì bản mới nhất là 3.0 alpha. Chỉ thêm thư viện ở sprint dùng tới nó.

## 5. Việc cần bạn làm

| Khi nào | Việc |
|---|---|
| Sprint 0 | Nói thử 5 câu bằng F9 ở chế độ mới |
| Sprint 1 | Dùng F9 với engine Rust một ngày |
| Sprint 1 | Mở tài khoản nhà phát triển Chrome Web Store, [phí một lần](https://developer.chrome.com/docs/webstore/register.md), và tự nộp bản tôi chuẩn bị |
| Khi bắt đầu sprint 5 | `omarchy windows vm install` (hỏi mật khẩu; cần 42 GB trống, máy còn 55 GB), rồi đăng nhập trang chat trong máy ảo |
| Sprint 2, 3 | Dùng bản mới cả ngày, báo chỗ khó chịu |
| Sprint 4 | Nhờ một người chưa biết dự án cài thử |
| Sprint 6 | Xin SignPath, giữ khóa ký bản cập nhật |

## 6. Mặc định tôi tự chọn, bạn đổi được

- Chỉ hỗ trợ Chrome ở bản đầu; Edge và Brave sau.
- Vẫn bỏ dấu chấm cuối câu và thêm một dấu cách, như hiện nay.
- Trang nào kém trên một hệ điều hành thì ẩn trang đó, không trì hoãn cả bản phát hành.
