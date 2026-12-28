# Nhật ký cải tiến

Mới nhất ở trên. Mỗi mục ghi: trước ra sao, vì sao, đã đổi gì, đo được gì. Phiên bản là `version` trong `ext/manifest.json`.

## 28/12/2026: thôi dùng một trang thì quyền micro được trả lại thật

Extension không đổi, vẫn là 0.28.9.

- **Trước:** bỏ một trang khỏi ứng dụng thì tiện ích trả quyền về "Hỏi", nhưng trang kịp báo "prompt" trước khi đóng và engine lại xin cấp, nên quyền vẫn là cho phép. Trang người dùng từng tự chặn thì không bị, vì tiện ích để yên trang đã chặn. Trang mở bằng `vbctl open` khi ứng dụng có nguồn khác thì bị cấp rồi trả lại lặp mãi.
- **Đổi:** engine nhớ trang đã thôi dùng và không xin cấp cho nó, tới khi được chọn lại; trang đang mở luôn được tính là đang dùng.
- **Đo được:** hai bài thử mới trượt trên mã cũ, đạt trên mã mới. Chưa thử trên trang thật.

## 28/12/2026: nút "Cho phép micro" (extension 0.28.9)

- **Trước:** trang bị người dùng chặn micro thì phải tự vào `chrome://settings/content/microphone` để mở lại.
- **Đổi:** dòng của trang đó có nút "Cho phép micro", kèm câu nói rõ quyền áp dụng cả cho tab họ tự mở. Bấm thì tiện ích cho phép, đè lên lựa chọn cũ. Thôi dùng trang thì lựa chọn cũ có hiệu lực trở lại. **Không tự mở lại khi chưa bấm**: người dùng đã quyết, vì luật của tiện ích mạnh hơn cài đặt Chrome nên tự làm là lấy mất quyền tắt micro của họ. Dòng lệnh có `vbctl unblock`.
- **Đo được:** Chrome for Testing trên Windows, profile đã chặn sẵn trong cài đặt: 2 giây sau vẫn bị chặn, bấm thì được phép. Nằm trong `pipeline.rs`. Trang thật, người dùng thử trên Windows 11: Grok và ChatGPT bị chặn thì báo ngay lúc nhấn phím, cho phép lại thì Grok 2/2 lượt, ChatGPT 4/4 lượt ra chữ.
- **Chưa thử:** đủ 5 lượt trên mỗi trang; Claude; `cargo e2e` trên Linux.

## 28/12/2026: quyền micro đổi lúc nào cũng thấy, và nói đúng lý do (extension 0.28.8)

- **Trước:** trang chỉ báo quyền micro lúc vừa tải. Người dùng chặn khi trang đang mở thì ứng dụng vẫn ghi "Sẵn sàng", nói xong mới lỗi "không mở micro", rồi trang còn bị tránh mười phút dù đã cho phép lại.
- **Đổi:**
  - `page.js` nghe sự kiện `change` của quyền và báo ngay. Quyền về "Hỏi" (đặt lại, hoặc "chỉ lần này" hết hạn) thì được tiện ích cấp lại.
  - Trang báo "denied" cũng được gửi `allowMicrophone`: Chrome tự chặn khi hộp thoại bị bỏ qua nhiều lần, mà chỉ `chrome.contentSettings` phân biệt được với người dùng chặn. Người dùng chặn thì tiện ích vẫn để yên.
  - Trang bị chặn thì lượt dừng ngay với mã mới `PAGE_MICROPHONE_BLOCKED`, không bấm nút, không tải lại trang, không xóa chữ gõ dở. Quyền còn ở "Hỏi" thì đợi tối đa 1 giây, không mở micro thật để khỏi bật hộp thoại ẩn.
  - Còn trang khác thì không thử trang bị chặn. Mọi trang đều bị chặn hoặc chưa đăng nhập thì báo ngay lúc nhấn phím.
  - Có quyền lại thì hết bị đánh dấu "vừa lỗi". Câu báo không mở được micro của máy nhắc xem quyền riêng tư của hệ điều hành.
- **Đo được:** Chrome for Testing trên Windows: chặn lúc trang đang mở thì ứng dụng thấy ngay, lượt hỏng sau 0,1 giây với đúng lý do, cho phép lại là chạy. Bài này nằm luôn trong `pipeline.rs`. `tests/extension` thử việc cấp và trả lại quyền với `chrome` giả.
- **Chưa thử:** trường hợp Chrome tự chặn (dựng lại không được, chỉ thử bằng `chrome` giả); quyền micro của Windows bị tắt; `cargo e2e` trên Linux.

## 28/12/2026: bỏ tên cũ webstt (extension 0.28.6)

- **Trước:** tên cũ `webstt` còn trong biến môi trường, đuôi địa chỉ `#webstt`, socket, bản Python và tài liệu.
- **Đổi:** `WEBSTT_*` thành `VOICE_BRIDGE_*`, `#voice-bridge`, `voice-bridge.sock`, `webstt.py` thành `voice_bridge.py`; giao thức tiện ích lên 3 để bản cũ bị báo là cũ. Người đang dùng phải đổi phím tắt và biến môi trường đã đặt theo tên cũ. Đoạn chuyển dữ liệu từ thư mục `webstt` giữ nguyên.
- **Chưa thử:** Linux, macOS, và bản Python (cần Linux).

## 28/12/2026: siết việc tự cấp quyền micro (extension 0.28.5)

- **Trước (0.28.4):** tiện ích cấp quyền cho bất cứ cửa sổ nào có `#voice-bridge`, kể cả đường link người khác gửi; trang bị chặn vẫn ghi "Sẵn sàng"; bỏ trang khỏi ứng dụng thì quyền vẫn còn.
- **Đổi:** engine gửi `allowMicrophone` sau khi khớp mã; thêm trạng thái `microphoneBlocked` và xếp trang đó sau khi chọn trang; gửi `microphoneSites` để trả lại quyền của trang đã bỏ.
- **Đo được:** bài thử đường ống bỏ cờ tự cấp micro của trình duyệt, Chrome for Testing trên Windows, tiện ích tự cấp được, 3/3 lượt. Chưa thử trên trang thật việc trả lại quyền và trang bị chặn.
- **Giới hạn:** trình duyệt đang tắt lúc bỏ trang thì không nhận được tin, quyền còn lại tới lần đổi nguồn sau mà nó đang giữ một trang.

## 28/12/2026: tiện ích tự cho phép micro cho trang chat (extension 0.28.4)

- **Trước:** trang chưa có quyền micro (`mic: prompt`) thì hộp thoại xin quyền nằm trong cửa sổ ẩn, không ai thấy. Trên một máy Windows, ChatGPT và Grok lượt nào cũng `PAGE_MICROPHONE_FAILED`, ứng dụng vẫn ghi "Ready".
- **Đổi:** `ext/background.js` đặt quyền micro thành cho phép bằng `chrome.contentSettings` khi tab của ứng dụng nối tới, chỉ khi người dùng đã đồng ý và trang còn ở "ask". Thêm quyền `contentSettings`; ghi vào PRIVACY.md. Người dùng chọn cách này thay cho việc chỉ cảnh báo.
- **Đánh đổi:** quyền áp dụng cả cho tab thường của trang đó, và do tiện ích giữ nên muốn chặn lại phải gỡ hoặc tắt tiện ích.
- **Chưa thử:** 5 lượt trên mỗi trang thật.

## 28/12/2026: cửa sổ chính mở rộng hơn

Extension không đổi, vẫn là 0.28.3.

- **Trước:** cửa sổ chính 480×560. Hyprland tự xếp cho lấp chỗ trống nên không thấy vấn đề; Windows giữ đúng cỡ đó, trên màn hình 1920×1080 trông nhỏ và trang chính phải cuộn, thanh cuộn to.
- **Đổi:** 600×800, mở giữa màn hình, `preventOverflow` để không tràn khỏi màn hình thấp; thanh cuộn mảnh.
- **Đo được:** Windows 11, 1920×1080, tỉ lệ 100%, hai trang chat: trang chính hiện đủ. Chưa xem ở tỉ lệ 125%, 150%, trên macOS và GNOME.

## 28/12/2026: Windows, phím nói chạy cả khi cửa sổ ứng dụng đang được chọn

Extension không đổi, vẫn là 0.28.3.

- **Trước:** trên Windows, giữ phím nói (`Ctrl+Space`) khi cửa sổ Voice bridge đang được chọn thì không có gì xảy ra, kể cả trong ô "Nói thử"; ở ứng dụng khác thì chạy. `tao` mặc định đăng ký Raw Input cho bàn phím, và khi đó hook `WH_KEYBOARD_LL` trong cùng tiến trình không được gọi lúc cửa sổ của nó đứng trước.
- **Đổi:** `src-tauri/src/lib.rs` đặt `DeviceEventFilter::Always`, tức không đăng ký Raw Input. Linux, macOS không bị ảnh hưởng.
- **Đo được:** người dùng thử trên Windows 11 thật, phím nói đã chạy khi cửa sổ ứng dụng đang được chọn. Chưa có bài thử tự động.

## 28/12/2026: ẩn cửa sổ chat cho chắc trên macOS và Windows, trang tải lại không làm mất lượt

Extension không đổi, vẫn là 0.28.3.

- **Trước:** trên Mac Intel của CI, cửa sổ chat báo là đã thu nhỏ mà vẫn nằm trên màn hình. Trình duyệt đang bận thì lệnh ẩn bị bỏ qua, không ai nhắc lại. Trên Windows, trang phải được vẽ (Gemini) bị ngừng vẽ khi ẩn. Trang kẹt tự tải lại thì có lúc lượt phát lại rơi vào trang cũ và báo "tab đã đóng hoặc tải lại".
- **Đổi:** macOS dời cửa sổ ra ngoài trước rồi mới thu nhỏ, hỏi hệ thống vẽ cửa sổ thay vì hỏi trình duyệt, và nhắc lại lệnh tới khi trình duyệt nghe. Windows để trang phải được vẽ ló 4 px ở góc, trong viền trong suốt. Engine thử lại một lần trên trang mới khi trang cũ mất lúc đang tải lại.
- **Đo được:** Mac Intel từ 0/2 lần chạy lên 6/6 lượt, cửa sổ ở ngoài tầm mắt theo hệ thống vẽ cửa sổ (Dock vẫn không thu nhỏ xong, nên trang còn tưởng mình đang hiện). Con số này tính từ lần chạy thứ hai của Chrome trên máy; lần đầu macOS làm Chrome đứng cả phút, bài thử không qua được. Apple Silicon 6/6, Windows 6/6. Windows, trang phải được vẽ: 61 tới 64 khung/giây lúc ẩn sau một ứng dụng phóng to, trước là 0; Chrome và Edge như nhau.
- **Chưa thử:** máy Mac và Windows thật, trang Gemini thật trên Windows.

## 28/12/2026: ô chọn trình duyệt hiện ảnh đại diện của profile

- **Trước:** mọi profile của một trình duyệt chỉ khác nhau ở cái tên, cạnh cùng một logo.
- **Đổi:** mỗi profile hiện ảnh tài khoản mà trình duyệt đang hiện, logo trình duyệt nhỏ ở góc; không có ảnh thì chữ cái đầu trên màu của profile. Ứng dụng đọc thêm tệp ảnh đó và hai màu trong `Local State` (PRIVACY.md đã ghi). Chỉ nhận tệp PNG thường, tối đa 4 MB và 1024 px, nằm ngay trong thư mục profile. Lệnh mới `profile_picture` trả byte thô; giao diện chỉ nêu trình duyệt và tên thư mục, không đưa được đường dẫn. Vẽ lên `<canvas>` nên CSP không đổi.
- **Đo được:** bài thử cửa sổ thật trên WebKitGTK đọc đúng màu điểm ảnh từ một profile giả. Chưa xem trên Windows, macOS.

## 28/12/2026: giao diện ba tab, hướng dẫn cài tiện ích ngay trong cửa sổ (extension 0.28.3)

- **Trước:** mọi thứ nằm trong một cột dài (trạng thái, trang chat, cài đặt, lịch sử, báo lỗi). Trình duyệt chưa có tiện ích thì chỉ có dòng đỏ, không nói cách cài. Nạp tay tiện ích (cách mọi người đang dùng) thì trang của nó ghi "Bản nạp tay để phát triển". Mọi trang đều cần đăng nhập thì phần trạng thái không có câu nào về việc đó.
- **Đổi:** ba tab Trang chính, Lịch sử, Cài đặt; ô Nói thử lên trang chính. Thẻ hướng dẫn ba bước khi có trang báo chưa có tiện ích, chép được địa chỉ và thư mục; Windows, macOS thì dẫn tới trang tải tệp zip. Màn hình đầu ghi rõ hai bước. Thẻ trạng thái luôn có biểu tượng và chữ. Trang của tiện ích viết lại cho người nạp tay, chỉ bước tiếp theo. Khung nổi giữ nguyên.
- **Rà lại theo Refactoring UI và Norman, rồi sửa:** ở cửa sổ 480×560 ô Nói thử bị cắt (đáy 610 px), nay đứng trên danh sách trang chat (đáy 322 px); bỏ nhầm trang thì có Hoàn tác; chưa có tiện ích thì thẻ trạng thái trỏ xuống hướng dẫn thay vì bảo "xem đã bật chưa"; chuyển tab về đầu trang; viền ô và nút từ 1,6:1 lên trên 3:1; chỉ Đăng nhập là nút nổi. Câu báo tiện ích cũ hay đang chờ đồng ý nay nói cách làm, vẫn vừa hai dòng trong khung nổi; trang tiện ích chỉ nhắc quay lại ứng dụng khi đã bật.
- **Nút Đồng ý dính đáy cửa sổ** (người dùng chọn): trước nằm dưới mép ở 480×560, phải cuộn mới thấy. Kèm câu ghi trang chat và trình duyệt sắp lưu, để không đồng ý mà chưa biết mình chọn gì. Câu hướng dẫn bật Developer mode không còn chỉ vị trí cho Edge.
- **Logo và biểu tượng:** logo thật (tệp SVG trong `src/shared/ui/logos/`, nguồn ở `SOURCES.md`) cho bốn trang chat, bốn trình duyệt và Voice bridge. Biểu tượng chức năng (`lucide-react`) chỉ ở tab, trạng thái và chép. Nút phụ đổi viền đậm thành nền nhạt, thẻ bỏ viền.
- **Sau khi người dùng xem bản chạy thật** (WebKit, màn hình tỉ lệ 1): ô tích mặc định và menu GTK trông nhòe, xấu; cỡ chữ và biểu tượng số lẻ (13,125 px; 22,5 px) làm chữ lem. Nay danh sách thả xuống vẽ trong trang (`@base-ui/react`, có sẵn bàn phím và trình đọc màn hình, không chèn `<style>` nên hợp CSP), ô tích và công tắc vẽ lại, mọi cỡ chữ và chiều cao dòng là số px chẵn. Đi hết các màn trên WebKitGTK với đúng CSP: không vi phạm, không tràn ngang.
- **Đo được:** `pnpm verify:front` và `pnpm test:native` đạt trên Linux. Ảnh chụp với dữ liệu giả, sáng và tối. Chưa xem trên Windows, macOS; chưa thử hướng dẫn với người mới thật.

## 28/12/2026: chạy trên Ubuntu GNOME từ 22.04 (QD-19)

Extension không đổi, vẫn là 0.28.2.

- **Trước:** trên Ubuntu ứng dụng mở được nhưng giữ phím không có gì xảy ra: phần Linux chỉ viết cho Hyprland.
- **Đã đổi:** tiện ích GNOME Shell (`gnome/`) lo phím nói, dán chữ, clipboard, cửa sổ chat ẩn và khung báo; lớp `desktop/gnome` gọi nó qua D-Bus. GNOME trước 48 không báo lúc nhả phím nên tiện ích giữ bàn phím trong lúc giữ phím nói. Ubuntu 22.04 còn PulseAudio, 24.04 có `pw-record` cũ: thu bằng `parec`. Gói `.deb` dựng trên 22.04.
- **Đo được:** với gói đã cài trên Ubuntu 22.04, 24.04, 26.04 (GNOME 42, 46, 50), micro ảo và trang giả: giữ để nói, rảnh tay, `Esc` đều đúng; đủ tám từ; chữ tới ô đang gõ sau 1,2 giây.
- **Chưa thử:** máy Ubuntu thật, micro thật, trang chat thật, khung báo nhìn bằng mắt.

## 28/12/2026: bộ cài cho mọi hệ và kiến trúc phổ biến (QD-18)

Extension không đổi, vẫn là 0.28.2.

- **Trước:** bản phát hành chỉ có gói Arch. Windows, macOS chỉ có bản dựng thử trong artifact của CI, cho một kiến trúc mỗi hệ.
- **Đã đổi:** `release.yml` dựng gói Arch x86_64, bộ cài Windows x64 và ARM64, `.dmg` universal cho Mac Apple Silicon lẫn Intel, và tệp zip của tiện ích, kèm `SHA256SUMS`, chứng nhận nguồn gốc và lời hướng dẫn cài. Trên máy sạch của từng kiến trúc: cài, mở, nạp đúng tiện ích sẽ phát hành, nói thử một câu qua cả đường ống. `preview.yml` bỏ, vì `release.yml` chạy tay được.
- **Sửa thêm:** bài khôi phục câu nói dở hỏng chập chờn trên Windows (L-S7-02).

## 28/12/2026: cả đường ống chạy trên máy Windows và macOS của CI (S7)

Extension không đổi, vẫn là 0.28.2.

- **Trước:** hai hệ này mới qua biên dịch, lint, bài thử đơn vị và bài thử cửa sổ chat. Chưa biết một câu nói có đi hết đường hay không.
- **Đã đổi:** CI dựng bản thử `.exe`, `.dmg` kèm [tờ hướng dẫn](14-thu-tren-windows-macos.md). `pnpm rust:chat-windows` chạy thêm `crates/engine/tests/pipeline.rs`: engine thật, extension thật, trang giả trong cửa sổ ẩn, tệp âm thanh thay micro. Máy chủ giả giải nén tiếng nhận được, chỉ trả chữ khi đủ tám từ và trang đang ẩn.
- **Đo được:** Windows 3/3 lượt, 3,9 tới 5,2 giây mỗi lượt; macOS 3/3, 3,9 tới 7,1 giây. Sáu lượt đều đủ tám từ.
- **Chưa thử:** máy thật, micro thật, phím nói, dán chữ, khung nổi và trang chat thật trên hai hệ này.

## 28/12/2026: chưa đăng nhập thì báo ngay (QD-17)

Extension 0.28.1.

- **Trước:** Gemini và ChatGPT cho đọc thử khi chưa đăng nhập, nên ứng dụng coi là dùng được. ChatGPT hết lượt thử sau một câu rồi báo lỗi khó hiểu (L-S5-01).
- **Đã đổi:** trang có nút mang đúng nhãn "đăng nhập", đang ở trang đăng nhập, hoặc đang bật hộp chặn đòi đăng nhập thì là chưa đăng nhập: không bấm nút mic, không đưa tiếng vào. Mọi nguồn đều chưa đăng nhập thì **nhấn phím là báo ngay**, không mở micro. Câu báo đổi thành "Bạn chưa đăng nhập trang chat".
- **Đo được:** bốn trang thật, profile trống: cả bốn báo cần đăng nhập ngay lúc tải, 20/20 lượt từ chối, không phím nào được bấm vào trang.

- **Thử trên trang đã đăng nhập** (hồ sơ của người dùng): Claude 5/5, ChatGPT 5/5, Gemini 1/1 đủ câu, không trang nào bị chặn nhầm. Grok người dùng cố ý đăng xuất thì báo đúng, đăng nhập lại thì dùng được.
- **Sửa thêm sau lần thử đó:** đăng nhập lại rồi mà còn hiện "vừa hỏng" và bị xếp sau thêm 10 phút. Lỗi chưa đăng nhập nay không đánh dấu trang là hỏng. `vbctl inspect` thêm `signedOut`, cho biết nút hay hộp nào làm trang bị coi là chưa đăng nhập (extension 0.28.2).

Phần dưới đây làm cùng bản, cho trường hợp đang dùng thì trang bật hộp chặn:

- **Trước:** ChatGPT chưa đăng nhập đọc được một lượt, rồi các lượt sau báo `trang không mở micro` hoặc `trang không trả chữ nào` (L-S5-01). Cả hai đều không chỉ ra việc phải làm.
- **Nguyên nhân:** trang bật hộp đăng nhập chặn cả trang, kèm câu "You've reached the dictation limit. Log in to continue.". Hộp bật lúc bấm nút (trang không hề xin micro) hoặc sau khi nghe xong (không trả chữ).
- **Đã đổi:** đang có hộp chặn cả trang đòi đăng nhập thì lượt hỏng báo `SIGN_IN_NEEDED`, trang chuyển sang "cần đăng nhập" và có nút Đăng nhập. Có trang khác thì câu vừa nói chuyển sang đó. Không tải lại trang, để mở cửa sổ ra là đăng nhập được ngay. Không cố lách giới hạn.
- **Đo được:** ChatGPT thật, chưa đăng nhập, 3 profile mới, mỗi profile 3 lượt: lượt đầu đủ câu, 6/6 lượt sau báo đúng là cần đăng nhập, không lần nào tải lại trang. Đóng hộp bằng `Esc` rồi hỏi lại thì trang dùng được. Phím trong phép đo này gửi bằng `xdotool` vào màn hình ảo, không qua Hyprland.

## 27/12/2026: gói cài cho Omarchy, báo bản mới, báo lỗi

Extension không đổi, vẫn là 0.28.0.

- **Trước:** muốn dùng phải tải mã nguồn, cài Rust và Node rồi tự dựng. Có bản mới thì không ai biết. Gặp lỗi thì phải tự tìm tệp nhật ký.
- **Đã đổi:**
  - Gói Arch 7,5 MB, kèm thư mục extension để nạp tay. Gỡ gói thì ứng dụng tự tắt cho gọn; lịch sử và cài đặt được giữ, và pacman in ra cách xóa.
  - Mỗi ngày hỏi GitHub một lần xem có bản mới không. Câu hỏi không có gì về người dùng, tắt được, và mất mạng thì im lặng.
  - Nút "Báo lỗi" soạn sẵn phiên bản, tình trạng nguồn và phần cuối nhật ký, cho đọc hết rồi mới chép. Tên tài khoản, email, thư mục nhà, tên micro và tên profile bị che.
  - README viết cho người dùng, Việt và Anh. Phần cho người phát triển ở [13](13-cho-nguoi-phat-trien.md).
- **Bộ thử mới bắt được:** vừa mở cửa sổ thì dữ liệu tới dần và đẩy các nút xuống, nên bấm ngay có thể trúng chỗ cũ. Bài thử nay đợi nút đứng yên.

## 27/12/2026: nút thoát, thôi nhắc mãi, CI nhanh hơn

Extension không đổi, vẫn là 0.28.0.

- **Trước:** chỉ thoát được ứng dụng từ khay, mà GNOME mặc định không có khay. Câu nhắc "Giữ phím trong lúc nói" hiện lại ba lần mỗi lần mở ứng dụng.
- **Đã đổi:** phần Cài đặt có nút "Thoát hẳn", và nói rõ là đóng cửa sổ thì ứng dụng vẫn chạy ngầm. Nhắc đủ ba lần thì thôi hẳn, kể cả khi mở lại.
- **Đã thử:** bấm nút trong ứng dụng thật, trong Hyprland riêng: thoát sau khoảng 200 ms, engine tắt và dọn socket.

**CI chạy lâu** (7 phút, có lượt 12 phút) dù bộ đệm trúng ở mọi việc. Đo từng bước thì ra:

| Mất thời gian vì | Trước | Đã đổi |
|---|---|---|
| Windows làm lint, bài thử đơn vị, rồi cửa sổ chat, lần lượt trên một máy | 7 phút, lâu nhất | Chia hai máy |
| `rust:chat-windows` chọn gói khác với `rust:native`, nên dựng lại cả thư viện | 43 giây trên Windows, 52 giây trên macOS | Dùng đúng lựa chọn đó: đo ở Linux còn 2,5 giây thay vì 20 |
| Ba máy e2e đều dựng kiểu phát hành, có LTO | 61–66 giây mỗi máy | CI bỏ LTO: đo ở Linux còn 29 giây thay vì 75 |
| Ba máy e2e chia việc không đều | 147–185 giây | Chia bốn máy theo số giây đã đo |
| PR nào cũng ghi bộ đệm, nên kho lên 12,2 GB, quá mức 10 GB của GitHub | 5–36 giây mỗi việc, và dễ bị xóa mất bộ đệm của `main` | Chỉ `main` ghi. Bộ đệm nhỏ hơn vì chỉ giữ số dòng trong thông tin gỡ lỗi |

- **macOS:** GitHub hiếm máy này, lượt 12 phút kia có 10 phút là đứng đợi. Nay macOS chạy trên `main` sau khi gộp, không chặn việc gộp (QD-16).
- **Đánh đổi:** CI thử bản không có LTO. `cargo e2e` ở máy mình vẫn có, và sprint 6 phải thử chính bản nằm trong gói cài.
- **Chưa đo:** cả lượt CI sau khi đổi. Lượt đầu chậm hơn, vì bộ đệm phải dựng lại từ đầu.

## 27/12/2026: cửa sổ chat trên Windows và macOS

Extension không đổi, vẫn là 0.28.0.

- **Trước:** ở hai hệ này ứng dụng báo "chưa hỗ trợ" khi cần mở trang chat, nên chưa nói được câu nào.
- **Đã đổi:** mở ngầm, ẩn, đưa ra để đăng nhập, và đóng trang chat. Con trỏ được trả về ô đang gõ. Trên macOS phải có quyền Trợ năng, là quyền mà phím nói cũng cần; chưa có thì không mở, để cửa sổ chat khỏi nằm chắn trước mặt.
- **Đo được** trên máy của GitHub, Chrome và Edge thật: con trỏ rời ô đang gõ 40–70 ms trên Windows, 0–1140 ms trên macOS. Trang ẩn vẫn trả lời server, chậm nhất 0,1 giây trên Windows, 0,4 giây trên macOS.
- **Bài thử bắt được:** trình duyệt vừa khởi động tự hiện lại cửa sổ ta vừa ẩn. Lần đầu tôi tưởng điều kiện của bài thử quá chặt nên nới ra, và suýt bỏ qua lỗi này.
- **Bác bỏ:** gửi phím thật vào cửa sổ ẩn trên Windows. Lúc được lúc không, tùy từng cửa sổ, nên đã bỏ hẳn.
- **Vá bảo mật:** phần canh lúc máy sắp ngủ lên `zbus` 6.9.0 (RUSTSEC-2026-0724). Trước đó một chương trình khác trên máy làm được cho nó thôi nghe, và máy ngủ khi đang nói thì micro không đóng kịp. Đã thử với logind thật.
- **Chưa thử:** bốn trang chat thật trên Windows và macOS, máy có nhiều màn hình, Gemini trên Windows (L-S5-06).

## 27/12/2026: chọn micro, vị trí khung nổi, ô nói thử

Extension không đổi, vẫn là 0.28.0.

- **Trước:** luôn thu bằng micro mặc định của hệ thống; khung nổi luôn ở cạnh dưới, che thanh công cụ của ứng dụng nào nằm ở đó.
- **Đã đổi:** phần Cài đặt chia hai mục, thêm chọn micro, ô "Nói thử", và chọn khung nổi ở cạnh trên hay cạnh dưới. Micro đã chọn mà rút ra thì cửa sổ nói rõ, và ứng dụng tạm dùng micro của hệ thống. Không có lựa chọn tắt hẳn khung nổi: micro đang mở thì người dùng phải thấy.
- **Đo được:** mỗi trang chat ẩn thêm khoảng 45–170 MB bộ nhớ, chưa đăng nhập ([05](05-so-do-do-tre.md), mục 6).
- **Đã thử:** `cargo e2e mic`: nói vào micro khác micro đã chọn thì không nghe thấy gì. `cargo e2e --app keys`: khung nổi lên đúng cạnh trên. Nói vào ô "Nói thử" trong ứng dụng thật, bằng tay, trong Hyprland riêng: ra đúng chữ. **Chưa thử:** micro thật thứ hai, Windows, macOS.

## 0.28.0 (27/12/2026): ghép cặp, từ khóa từ ứng dụng, báo cần đăng nhập

Extension và engine phải cùng lên bản này (`protocol` 2). Bản Python dự phòng vẫn dùng được extension mới.

- **Trước:** engine nhận mọi trang có `#voice-bridge`, nên cùng một trang mở ở hai profile thì lệnh tới cái mở sau cùng, và chương trình khác giả làm extension thì nhận được giọng nói. Trang đổi nhãn nút là phải đợi Store duyệt bản mới. Chưa đăng nhập và trang đổi giao diện báo cùng một câu.
- **Đã đổi:**
  - Mỗi cửa sổ chat có một mã ngẫu nhiên; engine chỉ gửi tiếng và nhận chữ từ đúng cửa sổ nó đã mở.
  - Từ khóa nhận nút gửi từ ứng dụng, thêm chín ngôn ngữ. Từ sai chỉ làm không tìm thấy nút, không làm bấm nhầm nút gửi.
  - Trang đòi đăng nhập thì báo sau khoảng 4 giây, kèm nút "Đăng nhập". Trước là đợi đủ 15 giây rồi báo chung chung.
  - Trang mở quá 12 giờ thì tự tải lại, chỉ khi không ai nói trong 10 phút và ô nhập đang trống.
  - Trang đứng giữa câu thì chỉ chèn phần im lặng còn thiếu, xem [11](11-dut-tu-va-bo-dem-chromium.md), mục 9.
  - **Câu đã hủy không còn để lại chữ.** Trước đó trang kiểu Claude ghi nốt chữ vào ô nhập sau khi đã dọn, và lượt sau đem lưu chữ đó như bản nháp. Nay dọn cả phần tới muộn; chữ người dùng tự gõ vào trang thì vẫn được giữ.
  - Hoàn tác một câu vừa hủy ra đủ từ cuối. Trước đó hủy là bỏ luôn vài chục ms tiếng còn trong bộ đệm micro.
- **Đo được:** trang giả đứng 400 ms giữa câu, chỗ hở dài nhất trong một từ: kiểu Claude 230–300 còn 60 ms, kiểu WebAudio 410–530 còn 170–290 ms. Từ cuối của câu vừa hủy: còn 106–128 ms trên 140, nay đủ 140.
- **Trang thật bắt được:** Claude chưa đăng nhập thì xóa sạch `sessionStorage`, extension mất dấu tab của mình. Trang giả không có chuyện này.
- **Bài thử bắt được:** nhóm `keys` hỏng một lượt trong ba, thiếu một từ khi hoàn tác. Lần theo đó mới ra cả hai lỗi về câu đã hủy ở trên. Đọc xong một tệp mà nói câu mới ngay thì bị báo "đang bận". Cố tình bỏ chốt chặn nút gửi, nới việc nhận mã, trả lại cách chèn im lặng cũ: cả ba đều đỏ.
- **Đã thử trên trang thật, profile trống, chưa đăng nhập:** Claude và Grok báo đúng là cần đăng nhập; Gemini đủ câu 5/5; ChatGPT đủ câu ở lượt đầu rồi không mở được micro ở các lượt sau (L-S5-01). Không có tin nhắn nào bị gửi. Lần thử này trước khi sửa phần câu đã hủy.
- **Chưa thử:** bốn trang thật **đã đăng nhập** với bản này, trang mở đủ 12 giờ thật, ngôn ngữ mới trên trang thật, Windows, macOS.

## 27/12/2026: chọn nguồn, và trang chat tự mở khi cần

Extension không đổi, vẫn là 0.27.0.

- **Trước:** ứng dụng luôn mở Claude và Grok bằng Chrome, profile mặc định. Trình duyệt đang tắt mà nhấn phím thì chỉ báo lỗi. Mở trang chat thì cửa sổ đó giành focus khoảng 0,1 giây. Brave không được nhận là trình duyệt.
- **Đã đổi:**
  - Lần đầu mở, ứng dụng nói rõ giọng nói đi đâu và rủi ro với tài khoản, rồi hỏi "Bạn đang dùng Claude ở đâu?". Chưa đồng ý thì không mở micro.
  - Mục Trang chat trong cửa sổ chính: thứ tự, trình duyệt và tài khoản, thêm, bỏ. Cần đăng nhập thì có nút đưa đúng trang đó ra, xong thì tự ẩn.
  - **Nhấn phím khi trình duyệt đang tắt thì nói được ngay**: tiếng được thu từ lúc nhấn, trang mở sau lưng.
  - Cửa sổ chat mở thẳng vào chỗ ẩn, ô đang gõ không mất focus.
  - Trình duyệt chưa cài extension thì nói rõ; cài xong thì trang tự mở lại.
- **Bài thử bắt được:** giữ `borrow` suốt một vòng lặp `for` có `.await`, clippy không thấy. Bộ thử bỏ sót tiến trình có tên lạ khi dọn dẹp.
- **Đã thử:** `cargo e2e opening`, nhóm mới, chạy Chrome, Chromium và Brave thật trong một Hyprland riêng. **Chưa thử:** trang chat thật với bản này, đăng nhập thật qua nút mới, Edge, Windows và macOS (hai hệ này chưa có mã mở cửa sổ chat).

## 27/12/2026: màn hình cài đặt

- **Trước:** muốn đổi phím, ngôn ngữ hay thời hạn lịch sử phải sửa tệp JSON rồi mở lại ứng dụng.
- **Đã đổi:** cửa sổ chính có phần Cài đặt: phím nói (bấm phím mới để đổi), ngôn ngữ, giữ lịch sử, khởi động cùng máy. Đổi là có tác dụng ngay, kể cả ở khay và khung nổi. Tắt lịch sử thì hỏi lại, vì việc đó xóa hết câu cũ.
- **Bài thử bắt được:** đổi phím khi đang giữ phím cũ thì phím mới không ăn trong 1,2 giây đầu, vì bị coi là phím cũ lặp lại.
- **Đã thử:** `cargo e2e keys` có thêm phép đổi phím lúc đang chạy; bấm phím thật qua Hyprland trong cửa sổ ứng dụng. **Chưa thử:** Windows, macOS.

## 27/12/2026: không mất câu — lịch sử, thử lại, khôi phục

Extension không đổi, vẫn là 0.27.0.

- **Trước:** bản thu chỉ nằm trong RAM. Tắt ứng dụng giữa chừng là mất câu đang nói; trang lỗi thì chỉ thử lại được đúng câu gần nhất. Chữ có sẵn trong ô chat bị dọn thì vào `drafts.txt`, không bao giờ xóa.
- **Đã đổi:**
  - Tiếng ghi ra đĩa ngay khi đang nói. Mở lại sau khi tắt đột ngột thì khung nổi hỏi "Khôi phục câu đang nói dở?".
  - Cửa sổ chính có lịch sử: sao chép, thử lại, khôi phục. Câu lỗi vẫn nằm đó, thử lại không phải nói lại. Dòng lệnh: `vbctl history`.
  - Chữ giữ 14 ngày, âm thanh 1 ngày, chỉnh bằng `keepHistory`. Chọn không lưu thì không ghi gì ra đĩa.
  - Bản nháp trong ô chat vào lịch sử, có hạn như chữ.
  - Đĩa đầy hay kho hỏng thì vẫn ra chữ, chỉ báo câu này không được lưu.
  - Câu đầu tiên sau khi mở trang chat không còn bị đứt một từ thành hai: engine giữ đệm 240 ms cho câu đó, trước là 60 ms. Câu đó ra chữ chậm hơn khoảng 0,1 giây. Trang đứng lâu hơn cả lớp đệm đó thì câu được phát lại một lần từ bản thu.
  - `turns.jsonl` có thêm `gaps`; `vbctl stats` có cột "hụt", để biết ngoài đời trang bị đứng giữa câu nhiều cỡ nào (L-S2-05).
- **Đo được:** câu đầu tiên sau khi mở Chromium, trên 24 máy CI: cách cũ hỏng 2/672, đệm 240 ms thì 0/1342. Một lần chạy CI sau đó vẫn hỏng một câu, vì trang đứng lâu hơn 240 ms; cho trang giả đứng 600 ms giữa câu thì bản trước hỏng cả hai trang, bản này đủ chữ cả hai. Engine bị giết khi đang nói thì đĩa chậm hơn bộ nhớ nhiều nhất một khung 20 ms. Mỗi phút nói chiếm khoảng 5,8 MB trong một ngày.
- **Bài thử bắt được:** cố tình bỏ việc ghi tiếng, tắt ghi đè khi xóa, và hoàn tác mà không ghi lại: cả ba đều đỏ. Soát lại mã thì thấy một bản nháp trên 1 MB làm **cả danh sách lịch sử không đọc được**; đã lặp lại bằng bài thử rồi sửa.
- **Chưa thử:** mất điện thật, đĩa đầy thật trên máy thật (mới giả lập trong bài thử), trang chat thật. Windows, macOS mới qua bài thử đơn vị của CI.

## 27/12/2026: phím nói riêng, nói rảnh tay, khung nổi, dán chắc hơn

Extension không đổi, vẫn là 0.27.0.

- **Trước:** phải tự gán `F9` trong Hyprland; mỗi lần nhấn, nhả là một tiến trình `vbctl`; chỉ có giữ để nói; biết đang nghe nhờ thông báo của hệ thống; clipboard cũ được trả lại sau đúng 0,4 giây và chỉ giữ một định dạng.
- **Đã đổi:**
  - Ứng dụng (và `vbctl serve`) tự gán phím lúc chạy. Phím đã có người dùng thì không giành, nói rõ của ai.
  - Chạm hai lần để nói rảnh tay, `Esc` để hủy, hủy rồi vẫn hoàn tác được, lỗi thì thử lại không phải nói lại.
  - Khung nổi ở cạnh dưới màn hình, sóng âm theo giọng thật, không bao giờ giành focus.
  - Khóa màn hình hay máy ngủ thì ngừng nghe; câu đang nói vẫn thành chữ, để ở clipboard.
  - Dán: chỉ trả clipboard cũ sau khi ứng dụng đích đọc xong, giữ đủ mọi định dạng. Không có ô nào nhận chữ thì để chữ ở clipboard và báo.
  - `vbctl press`, `release`, `toggle` chỉ gửi cạnh phím; engine lo phần còn lại. `vbctl` bản cũ vẫn dùng được với engine mới.
- **Bài thử bắt được lỗi thật:**
  - Trả clipboard cũ 200 ms sau lần đọc cuối, như Handy, thì trang đang bận vẫn dán ra nội dung cũ, vì Chromium dò trước rồi mới đọc thật.
  - Khung nổi hiện "Đang chuyển thành chữ" cho cả cú chạm đã bỏ.
  - Ứng dụng bị bảo tắt (`SIGTERM`) thì chết ngay, để lại phím bị nuốt.
- **Đo được** (Hyprland lồng nhau, trang giả): khung nổi hiện chưa tới 8 ms sau khi bấm phím. Tổng trễ trung vị so với bản trước, ba vòng xen kẽ, mỗi bên 93 lượt đều đủ chữ: Claude 760–776 so với 798–816 ms, Grok 833–859 so với 859–915, ChatGPT 1671–1727 so với 1789–1831.
- **Cái giá:** khung nổi phải dựng sẵn mới hiện kịp, nên ứng dụng chạy ngầm chiếm khoảng 244 MB, trước là 117 MB. Engine cũng nặng thêm 2 MB trên đĩa.
- **Đã thử:** cả bộ `cargo e2e --app` (91 phép đều đạt), `cargo e2e paste keys`, `cargo e2e --app keys`. **Chưa thử:** bàn phím thật, trang chat thật, cho máy ngủ thật, nhiều màn hình, và chưa ai chạy trên Windows, macOS.

## 0.27.0 — 27/12/2026: khóa JSON bằng tiếng Anh

- **Trước:** trả lời của engine, số đo của extension và `turns.jsonl` dùng khóa tiếng Việt không dấu (`dang_thu`, `trang`, `cho_on_dinh`…).
- **Đã đổi:** tất cả thành tiếng Anh, camelCase. Bảng tên cũ và mới: [05](05-so-do-do-tre.md), mục 1. Không đổi cách nghe, cách bấm nút hay đường âm thanh.
- **Tương thích:** `vbctl stats` đọc được cả dòng cũ; extension bản cũ vẫn chạy với engine mới và ngược lại. Bản Python và bản Rust **không gọi chéo được nữa**.
- **Đã thử:** `cargo e2e` cả bộ 91/91. Engine mới với extension 0.24.1: sáu nhóm chạy được, `claude` 11/11 đủ chữ; chỉ số đo `micClose` không hiện vì bản cũ gửi tên cũ. Bảng `vbctl stats` của 478 lượt thật giống hệt trước khi đổi. **Chưa thử** trên trang thật.

## 27/12/2026: ứng dụng tự chạy, không cần tmux

- **Trước:** phải mở tmux chạy `vbctl serve`, ứng dụng chỉ là một cửa sổ hỏi trạng thái, nhật ký mất khi đóng tmux.
- **Đã đổi:**
  - Engine chạy trong ứng dụng, tự mở Claude và Grok. `vbctl serve` đang chạy thì ứng dụng dùng cái đó, và thay chỗ khi nó tắt. F9 không phải đổi gì.
  - Có biểu tượng ở khay, khởi động cùng máy, chỉ một bản chạy. Đóng cửa sổ thì ứng dụng vẫn nghe phím.
  - Giao diện và khay có tiếng Việt, tiếng Anh, theo ngôn ngữ của hệ điều hành.
  - Nhật ký ra tệp, tối đa 4 MB. Diễn biến của lệnh `trace` có thể chứa nội dung nói nên chỉ hiện trên màn hình `vbctl serve`.
  - Dữ liệu chuyển từ `~/.local/state/voice-bridge` sang `voice-bridge`, một lần.
- **Phép thử mới:** câu đã nói không có trong nhật ký hay số đo; engine bị giết giữa lượt thì micro tự đóng.
- **Bắt được lỗi thật:** trên macOS engine **tắt ngay lúc bật**, vì hệ này không cho đặt quyền socket trước khi tạo. Trước đó mới chỉ biên dịch cho macOS nên không ai biết; bài thử với engine thật trên máy của GitHub báo hỏng ngay lần đầu.
- **Suýt làm hỏng:** bài thử chạy engine thật đã chuyển luôn dữ liệu thật trên máy sang thư mục mới. Đã trả lại đủ; nay engine chỉ chuyển khi dùng đúng chỗ mặc định.
- **Đo được:** ứng dụng chiếm khoảng 280 MB khi mở cửa sổ, 117 MB khi đóng (WebView bị hủy hẳn).
- **Đã thử:** ứng dụng thật trong màn hình và D-Bus riêng: mở, đóng, mở lần hai, bật tắt khởi động cùng máy, thoát ở khay. Cả bộ `cargo e2e --app` và `cargo e2e` đều đạt 90/90; tổng trễ trung vị trong ứng dụng so với `vbctl serve`: Claude 668 và 667 ms, Grok 722 và 722, Gemini 1346 và 1347, ChatGPT 1610 và 1577. **Chưa thử:** trên trang thật, trên thanh trạng thái thật của Omarchy, và chạy cả ngày.
- **Đổi tên sang tiếng Anh:** nhóm thử, `scripts/pack-extension.sh`, `src-tauri/icons/source/`, `drafts.txt` (trước là `o-nhap-cu.txt`). Bảng tên cũ và mới của nhóm thử: [02](02-thiet-ke-chi-tiet.md), mục 10.

## 0.26.0 — 27/12/2026: lỗi có mã, engine tự báo trạng thái

- **Trước:** giao diện phải hỏi engine từng lần, và muốn biết lỗi gì thì phải đọc câu tiếng Việt.
- **Đã đổi:** lệnh `watch` gửi trạng thái mỗi khi có thay đổi; mọi lỗi kèm một mã cố định, extension cũng gửi mã. Cách dùng `vbctl` không đổi, và vẫn nói chuyện được với bản Python.
- **Đã thử:** 4 bài với engine thật và extension giả; `cargo e2e` cả bộ, thêm `dan` và `hypr`. Lần chạy cả bộ có một phép hỏng vì máy đang biên dịch cùng lúc; chạy lại nhóm đó 5 lần lúc máy rảnh đều đạt. **Chưa thử** trên trang thật.

## 0.25.0 — 27/12/2026: chuẩn bị đưa extension lên Chrome Web Store

- **Tên và biểu tượng:** extension hiện là "Voice bridge", mô tả theo ngôn ngữ của Chrome (Việt hoặc Anh), có biểu tượng cây cầu. Trước đó tên `voice-bridge`, không biểu tượng.
- **Lệch phiên bản báo được cả hai chiều** (L-17). Trước đó extension mới hơn ứng dụng thì vẫn chạy và hỏng không rõ lý do; từ khi lên Store, extension tự cập nhật nên việc này sẽ thường gặp.
- **Xin đồng ý trước khi chạy** (L-S1-01): cài từ Store thì trang giới thiệu tự mở, nói rõ dữ liệu đi đâu; chưa bấm đồng ý thì engine từ chối và extension cũng tự chặn, để ứng dụng bản cũ không lọt qua. Rút lại lúc nào cũng được. **Bản nạp tay không hỏi**, nên cách dùng hiện nay không đổi.
- **Bài thử mới:** nhóm `dong_y`. Cố ý gỡ phần chặn trong extension thì nó báo hỏng.
- Không đổi đường âm thanh hay cách bấm nút.
- **Đã thử:** `cargo e2e` và `cargo e2e --exe voice_bridge.py` đạt hết trước khi thêm phần xin đồng ý; sau đó chạy lại `dong_y`, `kieu_a`, `loi3`, và cả bộ trong CI. **Chưa thử** trên trang thật.

## 0.24.1 — 26/12/2026: theo cảnh báo của SonarCloud

- Lỗi khi ghi âm thanh vào track nay về nhật ký server qua `detach()`, trước đó không ai bắt. Không đổi hành vi nào khác. Chưa chạy trên trang thật.

## 0.24.0 — 26/12/2026: hết đứt từ khi bơm trong trang

Đầy đủ, kèm cách đo lại khi Chrome lên bản mới: [11](11-dut-tu-va-bo-dem-chromium.md).

- **Trước:** trên trang giả, khoảng 2% số lượt có một từ nghe thành hai ("bay nam" → "bay bay nam"), chỉ ở trang nghe bằng WebAudio. Trên trang thật chưa từng bắt gặp: trong bốn trang chỉ Grok có thể dính.
- **Nguyên nhân:** giữa track và WebAudio của trang, Chromium có một bộ đệm lúc đầu trống. Khối kế tới muộn 0,01 ms là nó chèn một khối câm. Bơm bằng `AudioContext` thì không cách nào nạp trước vào đó. Đã chứng minh: 15/15 chỗ đứt trùng đúng sự kiện cạn đệm trong trace của Chromium.
- **Đã đổi:** ghi thẳng vào track, mở khóa bộ đệm rồi mới nạp trước, khối 60 ms. Bỏ hẳn `AudioContext` của ta.
- **Đo được** trên trang giả, sáu tới chín nhóm `ben` chạy cùng lúc:

| Bản | Lượt đứt từ | Trang WebAudio bị đứng 90–200 ms, số lượt đúng |
|---|---|---|
| 0.23.4 | 17/813 (2,1%) | 42/48 |
| Ghi thẳng, nạp trước 60 ms | 6/402 (1,5%) | |
| Thêm bước mở khóa | 0/540 | 15/48 |
| **Khối 60 ms (bản này)** | **0/994** | **47/48** |

- **Trang thật:** 126/126 lượt đủ câu, không lặp từ, gồm bốn lượt dài 34 giây. Tổng trung vị: Claude 676 ms, Grok 892, ChatGPT 1312, Gemini 1502.
- **Chậm hơn khoảng 30 ms** ở Claude (645 → 676, đo cùng buổi), vì phải chờ gom đủ khối 60 ms.
- **Suýt để lọt:** bản đầu đạt hết bài thử nhưng làm Claude thật chậm thêm khoảng 100 ms, vì nói xong là ngừng gửi trong khi Claude đợi thêm vài khối mới đóng micro. Đã sửa, và thêm trang giả đọc micro đúng cách của Claude.
- **Sửa thêm một lỗi cũ: trang tự tải lại xong mà lượt nói vẫn đợi 12 giây.** Server bỏ qua tên trang trong 1 giây sau khi trang báo sắp tải lại, để khỏi nhầm với tab cũ. Trang tải lại nhanh hơn 1 giây thì tin báo sẵn sàng bị bỏ qua, và không được gửi lại. Giờ extension báo lại sau 1,1 giây. Cùng một ca: 12,8–13,1 giây còn 1,2–2,2 giây; bản Python 12,9 còn 1,9. Bài thử cũ đặt ngưỡng 12 giây nên che mất, đã siết còn 6 giây.
- **Bài thử mới:** nhóm `dung` (trang bị đứng) và `kieu_d` (đọc micro như Claude). Đã thử cố ý làm hỏng từng phần: cả hai đều báo hỏng.
- **Giới hạn còn lại:** trang đứng liền quá khoảng 200 ms vẫn hụt tiếng, vì âm thanh đi qua luồng chính của trang.
- **Chưa thử:** giọng thật qua micro thật.

## 26/12/2026: bộ thử chuyển sang Rust

- **Trước:** `test/run.py` và `test/server.py`, 385 dòng Python, cần `uv`.
- **Đã đổi:** `crates/e2e`, chạy bằng `cargo e2e`. Giữ nguyên tên từng phép kiểm. Bộ Python thành bản dự phòng, để đối chiếu.
- **Đủ bài:** 69/69 phép của bộ Python (khi chạy với `vbctl`) đều có đối ứng, nhóm `hypr` 6/6, hai phép soi bên trong `daemon.py` thành bài thử đơn vị. Review độc lập chỉ ra bốn phép trong số đó đạt mà không thử gì trên bản Rust, và hai phép về trang hỏng có thể đạt rỗng; đã thay bằng phép có nghĩa. Bảng ở [02](02-thiet-ke-chi-tiet.md), mục 10.
- **Thêm:** nhóm `dan` cho phần dán chữ, trước đó chỉ là kịch bản tạm; bài thử cho chính phần "nhận dạng" của bộ thử.
- **Bắt được lỗi thật:** chạy trên mã cũ `c840839` thì báo đúng hai lỗi đã sửa ở 0.23.4 và ở `vbctl open`.
- **Tốc độ:** khoảng 95 giây cho cả bộ, chạy tối đa 2/3 số nhân (bộ cũ khoảng 60 giây, 14 nhóm một lúc).
- **Bộ thử lộ ra lỗi thật:** bơm trong trang thỉnh thoảng làm một từ bị đứt đôi. Đã tìm ra gốc và sửa ở 0.24.0, ngay trên.

## 26/12/2026: F9 chuyển sang lõi Rust

- **Trước:** F9 gọi `voice_bridge.py`, server là `daemon.py`, âm thanh qua micro ảo.
- **Đã đổi:** F9 gọi `target/release/vbctl`, `start.sh` tự dựng và chạy `vbctl serve`. Vì vậy F9 dùng cách bơm trong trang, không còn micro ảo. Màn hình server chỉ hiện số ký tự, không hiện câu đã nói.
- **`vbctl open` chỉ nhận bốn trang đã biết** và trang thử trên máy này, giống `voice_bridge.py`. Trước đó nhận mọi địa chỉ `http://`.
- **Phần dán chữ của `vbctl`**, thử trong một Hyprland riêng với cấu hình dán của Omarchy, 14/14 đạt: chữ có dấu, ngoặc, `$` và chữ Hán vào `foot` và Chromium đúng từng ký tự, không tự Enter; clipboard cũ (chữ, ảnh, trống) được trả lại; đổi cửa sổ khi đang chờ chữ thì không dán bừa; im lặng và trang lỗi báo đúng.
- **Trang thật qua bản Rust:** 12/12 lượt đủ câu (Claude 3, Grok 5, ChatGPT 2, Gemini 2). Claude khoảng 640 ms, ChatGPT 1270, Gemini 1500–1600, Grok 780–840; riêng lượt đầu của Grok ngay sau khi mở trang mất 4,8 giây, chưa rõ vì sao.
- **Tài liệu:** Rust là bản chính ở mọi hướng dẫn. `daemon.py` và `voice_bridge.py` giữ lại làm dự phòng và để đối chiếu.
- **Chưa thử:** giọng thật.

## 0.23.4 — 26/12/2026: xử lý hết cảnh báo của SonarCloud

- **Trước:** SonarCloud báo 18 chỗ trên `main`, và cổng chất lượng trượt vì hai lời hứa (promise) không ai bắt lỗi ở `page.js`.
- **Lỗi thật, đã sửa:**
  - **Trang hỏng đường bơm âm thanh thì im lặng.** `warm()` chạy ngoài khối bắt lỗi của `run()`, nên không báo lỗi, không gửi `clean`. Bài thử mới trong `khoa`: trước phải chờ 27,7 giây rồi nhận "trang không phản hồi", giờ báo đúng lỗi ngay. Việc không ai chờ nay đi qua `detach()`, lỗi hiện ở nhật ký server.
  - **Hai biểu thức chính quy chậm theo bình phương độ dài.** `no_dot` mất 25 giây với chuỗi `a.a.a…` 64 nghìn ký tự, giờ 3 ms. `raw()` trong `page.js` cũng vậy với nhiều dòng trống liền nhau, giờ dùng `chomp()`. Cách mới cho cùng kết quả trên 306 nghìn chuỗi đã thử.
  - **Socket không lùi về `/tmp` nữa** khi thiếu `XDG_RUNTIME_DIR`, mà dùng `/run/user/<uid>`. Ở `/tmp`, người dùng khác trên máy dựng sẵn được socket giả. Đổi cả ở bản Rust trên Linux, vì hai bản dùng chung socket.
  - **`voice_bridge.py open` chỉ nhận bốn trang đã biết** và trang thử `http://….localhost:<cổng>/`. Trước đây nhận mọi địa chỉ `http://`.
- **Sửa cho gọn, không đổi hành vi thấy được:** chờ trang dọn xong bằng sự kiện thay vì ngủ 30 ms một lần; khóa chống chạy hai server lấy trước khi vào asyncio (`only_one`); vài chỗ trong `start.sh` và trang thử.
- **Ghi nhận khi kiểm thử:** bài "trang tự ngắt giữa câu" thỉnh thoảng hỏng vì một từ bị lặp ở lượt đầu, khi 14 trình duyệt cùng khởi động. Mã cũ cũng vậy (2/70 lượt), nên không phải do bản này.
- **Đo được** trên trang thật, câu mẫu giọng tổng hợp, nhả phím đúng lúc dứt lời, mỗi ô 5 lượt; tổng trung vị (thấp–cao), ms:

| Trang | Micro ảo (mặc định) | Bơm trong trang |
|---|---|---|
| Claude | 612 (593–647) | 706 (683–724) |
| Grok | 1038 (714–2008) | 857 (809–994) |
| ChatGPT | 1287 (1218–1525) | 1339 (1263–1843) |
| Gemini | 1424 (1400–1607) | 1549 (1525–1580) |

- 40/40 lượt đủ câu, thêm ba lượt câu dài 34 giây (Claude, ChatGPT, Gemini) cũng đủ đầu và đuôi. Hụt tiếng một lần, bơm trong trang ở Claude, không mất chữ. Không trang nào gửi tin nhắn, ô nhập sạch. Tốc độ của Claude, ChatGPT, Gemini ngang bản 0.23.3. Grok chậm nhất ở lượt đầu, ngay sau khi mở trang.
- **Chưa thử:** giọng thật.

## 0.23.3 và lõi Rust — 26/12/2026

**Lõi Rust** (`crates/core`, `crates/engine`, lệnh `vbctl`) làm mọi việc của `daemon.py` và `voice_bridge.py`, cùng lệnh, cùng socket, chỉ dùng cách bơm trong trang. F9 vẫn dùng bản Python cho tới khi người dùng chuyển.

- **Nghe ra tiếng nói:** khớp bản Python từng khung trên cùng tín hiệu (`crates/core/tests/golden.rs`).
- **Nhịp phát viết lại, không giữ như bản Python.** Trước đệm hai lần: engine giữ 80 ms, trang đệm thêm 60–240 ms. Giờ có khung là gửi ngay, tiếng đang chờ gửi cũng được tính là đệm. Từ lúc dứt lời tới lúc bấm dừng ở Claude: 421 xuống 251 ms.
- **Trang thật**, nhả phím đúng lúc dứt lời, 5 lượt mỗi ô, tổng trung vị (thấp–cao), ms, hai bản đo liền nhau, không xen kẽ:

| Trang | Rust, bơm trong trang | Python, micro ảo | Đủ câu |
|---|---|---|---|
| Claude | 629 (608–668) | 648 (625–661) | 5/5 và 5/5 |
| ChatGPT | 1267 (1238–1335) | 1245 (1221–1255) | 5/5 và 5/5 |
| Gemini | 1494 (1461–1751) | 1435 (1404–1472) | 5/5 và 5/5 |

- **Micro kẹt mở khi nhấn và nhả gần như cùng lúc:** hết (0/7; bản Python kẹt 4/4).
- **Lệnh bắt đầu thu:** 7 ms, bản Python khoảng 40 ms. Engine dùng 3 MB RAM.

**Extension**, có tác dụng cho cả hai bản:
- **Trang không còn kẹt khi hủy quá sớm.** Hủy sau khi bấm nút mà trang chưa kịp mở micro thì trang đứng ở "đang ghi" và mọi lượt sau hỏng. Giờ đợi trang mở xong rồi bấm dừng; nếu vẫn gặp trang kẹt thì tải lại.
- Gửi kèm phiên bản giao thức, để ứng dụng và extension không cần trùng đúng phiên bản.

**Chưa thử với bản Rust lúc đó:** giọng thật, Grok, và phần dán chữ của `vbctl`. Xem mục trên.

## 0.22.0 — 26/12/2026: bơm trong trang không còn cần ai bấm vào trang

- **Trước:** ngoài Hyprland, Chrome khóa âm thanh tự tạo tới khi có người bấm vào trang, và chưa có cách mở.
- **Đã đổi:** trong lúc nói, `page.js` mở kèm micro thật rồi bỏ hết tiếng đó (`openReal`, `closeReal`). Chỉ áp dụng cho `VOICE_BRIDGE_INPUT=page`; mặc định vẫn là micro ảo nên F9 không đổi.
- **Bài thử mới:** nhóm `khoa`, không cờ autoplay, không thao tác nào. Bản cũ hỏng 8/8 lượt trong cùng điều kiện, bản mới đạt.
- **Đo được** trên trang thật, giọng tổng hợp, cách bơm trong trang; tổng trung vị (thấp–cao), ms:

| Trang | Nhả phím đúng lúc dứt lời, 5 lượt | Cũng vậy, trên cửa sổ mới tinh, 5 lượt | Câu dài 34 giây, 3 lượt |
|---|---|---|---|
| Claude | 677 (657–691) | 739 (691–819) | 416 (415–463) |
| ChatGPT | 1364 (1334–1497) | 1365 (1348–1616) | 1825 (1818–2114) |
| Gemini | 1960 (1892–1992) | 1690 (1528–2078) | 1097 (1073–1122) |

- 39/39 lượt đủ đầu và đủ đuôi. Câu dài khớp 118–120 trên 120 từ. Hụt tiếng một lần, ở một lượt dài của Claude, không mất chữ.
- **Chậm hơn micro ảo khi nhả phím đúng lúc dứt lời.** Cùng câu mẫu, 5 lượt mỗi trang, đo ngay sau đó (không xen kẽ), micro ảo: Claude 624 (604–646), ChatGPT 1244 (1228–1566), Gemini 1428 (1404–1432), đều đủ câu. Tức là cách mới thêm khoảng 50–115 ms ở Claude, 120 ms ở ChatGPT, 260–530 ms ở Gemini. Một phần là đệm 60–240 ms trong trang; phần của Gemini chưa rõ vì sao. Có khoảng im trước khi nhả phím thì hai cách ngang nhau (bản 0.21.3).
- **Chưa thử:** giọng thật, Grok, Windows, macOS.

## Server, 26/12/2026: giữ tham chiếu cho việc chạy ngầm

- **Trước:** `on_msg` tạo ba việc chạy ngầm (nạp lại tiện ích, nhấn F24 mở khóa âm thanh, nhấn phím trang cần) mà không ai giữ. asyncio chỉ giữ tham chiếu yếu, nên Python có thể dọn mất việc đang chờ. SonarCloud chỉ ra chỗ này.
- **Mức độ:** chưa thấy lần nào xảy ra thật. Khi nhấn phím, luồng phụ của `to_thread` tình cờ giữ hộ. Sửa để phòng, không phải để chữa một lỗi đã gặp.
- **Đã đổi:** `Daemon.spawn` giữ tác vụ tới khi xong. Việc chạy ngầm mới phải dùng nó, không gọi thẳng `asyncio.create_task` rồi bỏ đó.
- **Kiểm chứng:** bài mới trong `loi3` ép dọn bộ nhớ khi ba việc đang chờ: mã cũ mất cả ba, mã mới giữ đủ.

## 0.21.3 — 26/12/2026: thử đưa âm thanh thẳng vào trang (mặc định vẫn là micro ảo)

- **Vì sao:** micro ảo chỉ có trên PipeWire. Muốn chạy trên Windows và macOS mà không cài driver thì phải bơm âm thanh trong trang.
- **Đã đổi:** thêm `PagePlayer` (`daemon.py`) và `play`, `likeMic` (`page.js`), bật bằng `VOICE_BRIDGE_INPUT=page`. Dùng chung cho cả hai cách: trang tự đóng micro ba lần liền mà không ra chữ thì báo lỗi, không lặp mãi.
- **Đo được**, trang thật, hai cách xen kẽ, mỗi ô 5 lượt, câu mẫu giọng tổng hợp có khoảng im ở cuối; tổng trung vị (thấp–cao), ms:

| Trang | Trong trang | Micro ảo | Đủ câu | Hụt tiếng |
|---|---|---|---|---|
| Claude | 413 (404–421) | 424 (407–435) | 5/5 và 5/5 | 0 và 0 |
| ChatGPT | 1283 (1061–2359) | 1090 (1034–1315) | 5/5 và 5/5 | 0 và 0 |
| Gemini | 853 (818–857) | 838 (805–857) | 5/5 và 5/5 | 0 và 0 |

- ChatGPT chênh ở phần trang xử lý (`trang_xu_ly`), không ở phần Voice bridge (`xa` 52 so với 57). Chưa rõ là ngẫu nhiên hay do cách mới.
- **Chưa biết:** nhả phím ngay khi dứt lời trên trang thật (đệm 60–240 ms sẽ cộng vào), giọng thật, câu dài, Grok, và cách mở khóa âm thanh trên Windows/macOS.

## 26/12/2026: tắt rồi mở lại Chrome không còn mất tab (`voice_bridge.py`, extension vẫn 0.20.2)

- **Trước:** Voice bridge đang chạy, người dùng đóng hết cửa sổ Chrome rồi mở lại thì chỉ thấy New Tab, không có tab cũ.
- **Nguyên nhân:** cửa sổ chat ẩn mở bằng `--new-window` là cửa sổ duyệt web bình thường, nên Chrome coi phiên cũ vẫn còn và không khôi phục.
- **Đã đổi:** `open` mở bằng `--app=URL#voice-bridge`.
- **Đo được:** tái hiện và kiểm trên profile tạm, kết quả ở [04](04-kinh-nghiem.md), mục Chrome. Chưa thử bằng cách đóng Chrome thật của người dùng.
- **Trang thật, kiểu cửa sổ mới**, máy khác, câu mẫu giọng tổng hợp 5–6 giây, không trộn tiếng ồn, mỗi trang 5 lượt, tổng thời gian trung vị (thấp–cao):

| Trang | Đủ câu | ms |
|---|---|---|
| Claude | 5/5 | 411 (401–459) |
| ChatGPT | 5/5 | 1335 (1069–1554) |
| Gemini | 5/5 | 906 (841–1133) |

Không so trực tiếp được với số ở mục dưới vì khác máy và khác câu mẫu. Grok chưa kiểm: profile chưa đăng nhập nên trang không có nút đọc chính tả.

## 0.20.2 — 25/12/2026: nhanh hơn 2,5 lần

### Kết quả

Giọng thật, micro thật, phím F9, trang Claude. Tính từ lúc nhả phím tới lúc có chữ, trung vị (thấp–cao), đơn vị ms.

| Khâu | 0.19 (14 lượt) | 0.20.2 (10 lượt) | Thay đổi |
|---|---|---|---|
| **Tổng** | 1294 (717–1543) | **518** (456–645) | **−60%** |
| Nhận ra người nói đã dứt lời (`xa`) | 488 (84–604) | 108 (54–237) | −78% |
| Claude xử lý (`trang_xu_ly`) | 282 (265–320) | 292 (266–312) | không đổi |
| Chờ chữ cuối (`cho_on_dinh`) | 504 (346–711) | 112 (93–117) | −78% |

10/10 lượt ra chữ, không lỗi. Câu 64 giây không chậm hơn câu 4 giây. Grok, đo bằng câu mẫu: 967 → 600. ChatGPT và Gemini gần như không đổi vì phần lớn thời gian là của trang. Số đầy đủ: [05-so-do-do-tre.md](05-so-do-do-tre.md).

### 1. Nhận biết dứt lời trong nền ồn

- **Trước:** đo đỉnh sóng thô. Nền ồn thì tưởng còn đang nói, lượt nào cũng chờ hết 300 ms.
- **Nguyên nhân:** tiếng ồn của micro gần như toàn bộ là ù trầm dưới 100 Hz, to hơn cả giọng và dao động 20 lần. Nâng ngưỡng không giải quyết được.
- **Đã đổi** (`Audio.level`, `Audio.add` trong `daemon.py`):
  - Lọc bỏ dưới 200 Hz rồi mới đo độ to.
  - Ngưỡng bằng 1,7 lần nền. Tiếng động nhỏ hơn giọng chính 20 lần thì bỏ qua, kể cả người khác nói ở xa.
  - Ngưỡng mới được áp dụng lại cho các khung đã thu.
  - Cả lượt chỉ có tiếng nền thì không còn bị coi là có lời.
- **Đo được:** với câu thật trộn tiếng ồn cùng phổ, thời gian thu thêm sau khi nhả phím giảm từ 340 xuống 60 ms, không cắt lời ở mọi mức giọng đã thử.

### 2. Trả chữ ngay khi máy chủ báo hết chữ

- **Trước:** chờ chữ đứng yên khoảng nửa giây vì không biết còn chữ nào sắp về không.
- **Phát hiện:** Claude luôn gửi một tin kết thúc sau chữ cuối. Grok cũng có tin tương tự.
- **Đã đổi** (`shape`, `harvest`, `doJob` trong `ext/page.js`): trang **tự học** loại tin chỉ đến đúng một lần và sau cùng. Ba lượt liền giống nhau mới dùng, sai một lần là học lại. Không có dòng nào viết riêng cho từng trang.
- **An toàn hơn trước:** đã biết trang có tin kết thúc mà tin chưa tới thì chờ thêm, nên mạng chậm không làm cụt câu.
- **Riêng tư:** chỉ xem tên trường và loại tin, không lưu nội dung.

### 3. Bỏ dấu chấm cuối lượt nói

- Trang nào cũng tự thêm dấu chấm ở cuối. Giờ Voice bridge bỏ dấu **cuối cùng** trước khi chèn chữ (`no_dot` trong `daemon.py`).
- Giữ nguyên `?`, `!`, `...`, chữ viết tắt như `v.v.` và mọi dấu chấm ở giữa.
- Đã thử 20 lượt trên bốn trang thật: không lượt nào còn dấu chấm cuối, dấu hỏi và dấu chấm giữa câu còn nguyên.

### 4. Sửa lỗi: F9 cắt ngang lượt đọc từ file

Nhả F9 khi một lệnh `file` đang chạy từng làm lượt đó dừng sớm, và chữ của file bị dán vào cửa sổ đang dùng. Giờ `stop` chỉ dừng lượt thu từ micro.

### 5. Công cụ đo và kiểm thử

- `trace` ghi thêm sự kiện mạng (chỉ hình dạng tin).
- Số đo có thêm `thu_them`, `chot`, `nen_giong`.
- Nhóm kiểm thử mới `ket`: học tin kết thúc, mạng chậm, trang thôi gửi tin, chữ đến sau cả tin kết thúc. `loi1` có thêm bài cho mục 3 và 4.

### Còn tồn đọng

- Lượt đầu sau khi micro ngủ mất khoảng 0,48 giây mới thu được tiếng. Nói cùng lúc nhấn phím cũng có thể mất từ đầu (nghi ngờ, chưa chứng minh). Cách xử lý là giữ micro luôn sẵn sàng; người dùng chưa quyết.
- `sparse()` (nghi thiếu chữ) kém nhạy hơn trước khi giọng nhỏ, vì cách đo mới tính ít khung có tiếng hơn. Chỉ đáng kể với Gemini.
- Gemini vẫn hay cụt câu cuối (3/5 đủ), nên chỉ để dự phòng.

## 0.19 — 25/12/2026: bản đầu tiên trên GitHub

Chạy được từ đầu tới cuối: giữ F9, nói, nhả, chữ hiện ở con trỏ, qua bốn trang Claude, Grok, ChatGPT, Gemini. Những lỗi đã sửa trước bản này nằm ở [04-kinh-nghiem.md](04-kinh-nghiem.md).
