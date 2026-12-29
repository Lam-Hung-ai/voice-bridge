# Lỗi

Mọi lỗi và vấn đề, kể cả của mã cũ. Đây cũng là nơi **sprint này báo lỗi cho sprint kia**. Mức độ và luật ghi: [README](README.md).

Ví dụ cho S5, chạy lúc bắt đầu làm và trước khi mở PR:

```bash
git fetch -q && git show origin/main:docs/nhat-ky/loi.md > /tmp/loi.md
grep -E '\| S5 \| (Mới|Đã nhận)' /tmp/loi.md      # lỗi giao cho S5
grep -E '^\| L-S5-.*\| Đã sửa' /tmp/loi.md        # lỗi S5 đã báo, đang chờ S5 thử lại
```

## Báo lỗi cho sprint khác

1. Thêm một dòng vào mục của **sprint mình**, mã `L-S<sprint của mình>-<số>`, ví dụ `L-S3-01`. Mã theo sprint nên hai sprint cùng ghi không bao giờ trùng.
2. Cột **Giao cho**: sprint giữ vùng mã đó, tra ở [10](../10-ke-hoach-sprint.md), mục 2. Trạng thái: `Mới`.
3. Ghi đủ để người khác lặp lại được: làm gì, thấy gì, đáng lẽ phải ra sao, hệ điều hành, commit.
4. Lỗi chặn việc của mình thì ghi `Chờ L-S3-01` ở task đang làm, rồi làm task khác.
5. Đưa dòng này vào `main` ngay bằng một PR chỉ sửa `docs/nhat-ky/`, đừng đợi PR mã. Chưa vào `main` thì sprint kia chưa thấy.

**Không tự sửa mã trong vùng của sprint khác**, trừ hai trường hợp: lỗi Nghiêm trọng, hoặc sprint đó đã đóng. Khi đó vẫn phải ghi lỗi trước khi sửa.

| Trạng thái | Nghĩa | Ai đổi |
|---|---|---|
| `Mới` | Vừa báo | Bên phát hiện |
| `Đã nhận` | Có task lo việc này | Bên nhận |
| `Đã sửa (<commit>)` | Đã sửa, có bài thử chặn tái phát | Bên nhận |
| `Đóng` | Thử lại đúng cách đã báo, thấy hết lỗi | **Bên phát hiện** |
| `Không phải lỗi (<lý do>)`, `Để sau` | Không sửa lúc này | Bên nhận; `Để sau` phải có người dùng đồng ý |

## Trước khi chia sprint

L-01 tới L-26 trùng số "vấn đề" trong các bản cũ của kế hoạch.

| Mã | Mức | Lỗi | Bằng chứng | Giao cho | Trạng thái |
|---|---|---|---|---|---|
| L-01 | Nghiêm trọng | Nhấn và nhả F9 gần như cùng lúc thì **micro kẹt mở**, tới 10 phút | Đo: hai lệnh gửi cùng lúc 4/4 lượt kẹt; cách nhau từ 20 ms trở lên thì 0/20 | S1 | Đóng |
| L-02 | Nghiêm trọng | Tắt server giữa chừng là **mất câu đang nói** | Bản thu chỉ nằm trong RAM | S4 | Đã sửa (S4) |
| L-03 | Trung bình | Clipboard cũ được trả lại sau đúng 0,4 giây, và chỉ giữ một định dạng | Đọc mã `insert()`; Handy từng gặp lỗi dán ra nội dung cũ vì hẹn giờ cố định | S3 | Đã sửa (S3) |
| L-04 | Cao | Chữ nhiều dòng dán vào terminal **có thể chạy như lệnh** | Đọc mã: ô nhập nhiều đoạn được ghép bằng dấu xuống dòng. Chưa gặp thật | S1 | Đóng |
| L-05 | Nghiêm trọng | Câu nói được in nguyên văn ra màn hình server | `deliver()`. Hiện chỉ hiện trong tmux; đóng gói thành ứng dụng thì sẽ vào nhật ký | S1 | Đóng |
| L-06 | Cao | Extension phải **trùng đúng phiên bản** với server | Store tự cập nhật, nên hai bên lệch nhau là bình thường | S1 | Đóng |
| L-07 | Cao | Chương trình khác trên máy có thể giả làm extension | Server chỉ xét tiêu đề `Origin`. Sửa dùng chung mã ghép cặp với việc phân biệt profile. Còn lại: người dùng khác trên cùng máy đọc được mã từ dòng lệnh của trình duyệt | S5 | Đã sửa (0.28.0) |
| L-08 | Cao | Cùng một trang mở ở hai profile thì lệnh tới cái mở sau cùng | `Daemon.owner` theo tên trang | S5 | Đã sửa (0.28.0) |
| L-09 | Trung bình | Khung nổi trong suốt bị **mờ như bóng ma** trên WebKitGTK 2.54, đúng bản trên máy bạn | Handy đã gặp và có cách sửa (`webkit_renderer.rs`) | S3 | Đã sửa (S3) |
| L-10 | Trung bình | Bản nháp sao lưu ở `drafts.txt` không bao giờ được xóa | Đọc mã | S4 | Đã sửa (S4): bản nháp vào lịch sử, có hạn; tệp cũ tự xóa khi quá hạn |
| L-11 | Cao | Trang chat đổi giao diện thì **mọi người hỏng cùng lúc**, sửa phải chờ Store duyệt | Từ khóa nhận nút nằm trong extension. Từ khóa nay gửi từ ứng dụng; trang đổi hẳn cách làm thì vẫn phải sửa extension | S5 | Đã sửa (0.28.0) |
| L-12 | Trung bình | Cửa sổ chat mở nhiều ngày liền có thể cũ hoặc hết đăng nhập | Chưa thử. Nay tải lại sau 12 giờ, chỉ khi không ai nói trong 10 phút; bài thử giả giờ, chưa chạy đủ 12 giờ thật | S5 | Đã sửa (0.28.0) |
| L-13 | Trung bình | CI không chạy `cargo e2e` | Cần Chrome và PipeWire | S1 | Đã sửa (S1-OPS-02) |
| L-14 | Trung bình | Bơm trong trang **chậm hơn micro ảo** khi nhả phím đúng lúc dứt lời: Claude khoảng 50–115 ms, ChatGPT 120 ms, Gemini 260–530 ms | Đo trên trang thật ([07](../07-nhat-ky-cai-tien.md)) | S1 | Đóng (còn ngang nhau) |
| L-15 | Cao | Cổng `GlobalShortcuts` trên Hyprland **không tự gán phím** cho ứng dụng | [Tài liệu Hyprland](https://github.com/hyprwm/hyprland-wiki/blob/main/content/configuring/core/binds/globals.md): cần một dòng `hl.dsp.global` trong cấu hình. Chưa chạy thử | S3 | Đã sửa (S3) |
| L-16 | Cao | Extension trên Store nhiều khả năng **có ID khác**, còn engine chỉ nhận một ID cố định | `EXTENSION_ID` trong `config.rs`; [Store cấp khóa riêng](https://developer.chrome.com/docs/extensions/reference/manifest/key) | S1 | Đã nhận |
| L-17 | Trung bình | Extension mới hơn ứng dụng thì **không ai báo**, chỉ báo chiều ngược lại | `outdated` trong `on_tabs()` chỉ xét `protocol < PROTOCOL` | S1 | Đã sửa (0.25.0) |
| L-18 | Cao | Nhấn, nhả, dán chữ, mở và đóng trang nằm trong lệnh `vbctl`, ứng dụng **không gọi lại được** | `press`, `release`, `insert`, `open`, `close` trong `crates/engine/src/main.rs` | S2 | Đã sửa (S2) |
| L-19 | Trung bình | Engine **chỉ in nhật ký ra màn hình**, bỏ tmux là mất dấu vết lỗi | Macro `log!` trong `lib.rs` | S2 | Đã sửa (S2) |
| L-20 | Trung bình | Lõi báo lỗi bằng **câu tiếng Việt**, có ba chỗ so chuỗi để rẽ nhánh, nên không dịch được | `contains("không trả chữ")` trong `engine.rs`, hai chỗ trong `release()` | S2 | Đã sửa (S2) |
| L-21 | Nghiêm trọng | Khóa màn hình hoặc máy ngủ khi đang thu thì **micro có thể vẫn mở** | Suy luận, chưa thử. Nói rảnh tay làm việc này dễ gặp hơn | S3 | Đã sửa (S3) |
| L-22 | Trung bình | Brave và Edge **không được nhận là trình duyệt** | `is_browser()` chỉ nhận tên cửa sổ có "chrom". Nay nhận đủ; Chrome, Chromium, Brave đã thử thật trong `cargo e2e opening`, Edge thì chưa | S5 | Đã sửa |
| L-23 | Trung bình | Từ khóa nhận nút chỉ có tiếng Việt, Anh, Trung | `DICT`, `STOPS`, `DONE` trong `page.js`. Thêm chín ngôn ngữ, dịch theo từ điển, chưa đối chiếu trang thật nào | S5 | Đã sửa (0.28.0) |
| L-24 | Trung bình | CI chưa dựng gói cài, chưa thử trên cửa sổ thật | `quality.yml` | S6 | Đã sửa (S6) |
| L-25 | Cao | Bản Linux **không có cách báo có bản mới**, nên sửa từ khóa nút xong cũng không tới được người dùng | Kế hoạch cũ chỉ có tự cập nhật cho Windows | S6 | Đã sửa (S6) |
| L-26 | Trung bình | Hyprland ngoài Omarchy: dán vào terminal nhiều khả năng hỏng, vì dùng `Ctrl+V` | `paste()` trong `hyprland.rs`. Chưa thử | — | Để sau |
| L-27 | Trung bình | `rust:portable` **không kiểm vỏ Tauri**, nên mã ứng dụng có thể hỏng trên Windows, macOS mà không ai biết | Chạy thử 27/12/2026: Windows kiểm được từ Linux và đạt; macOS thì không, vì cần trình biên dịch của Apple | S1 | Đã sửa (S1-OPS-03) |
| L-28 | Thấp | Ghi chú đầu `src-tauri/src/lib.rs` còn nói phần nghe do `daemon.py` làm | Đọc mã | S2 | Đã sửa (S2) |

## S1 phát hiện

| Mã | Mức | Lỗi | Bằng chứng, cách lặp lại | Giao cho | Trạng thái |
|---|---|---|---|---|---|
| L-S1-01 | Cao | Extension **chưa hỏi người dùng đồng ý** trước khi dùng dữ liệu, Store có thể từ chối | [Google yêu cầu](https://developer.chrome.com/docs/webstore/program-policies/user-data-faq/) nói rõ và xin đồng ý ngay trong giao diện của sản phẩm, trước khi thu hay xử lý dữ liệu; ghi trong trang giới thiệu là chưa đủ. Extension hiện không có giao diện nào | S1 | Đã sửa (0.25.0) |
| L-S1-02 | Trung bình | Kế hoạch S3 ghi dán an toàn theo `paste_tx` của Handy, nhưng họ **không có phần này cho Linux** | `paste_tx/` chỉ có `windows.rs`, `macos.rs` (commit `cbde284e`) | S3 | Đã sửa (S3) |

## S2 phát hiện

| Mã | Mức | Lỗi | Bằng chứng, cách lặp lại | Giao cho | Trạng thái |
|---|---|---|---|---|---|
| L-S2-01 | Trung bình | Mở trang chat thì cửa sổ đó **giành focus khoảng 0,1 giây** rồi mới trả lại; đang gõ đúng lúc ấy là rơi phím vào trang chat | Ghi cửa sổ có focus mỗi 0,1 giây trong lúc chạy nhóm `hyprland`: 3/3 lần mở đều thấy. Mã cũ cũng vậy (`open_chat`, Linux). Nay mở bằng quy tắc cửa sổ của Hyprland: xem 233 lần trong lúc mở trang hai lượt, focus không đổi lần nào (`cargo e2e opening`) | S5 | Đã sửa |
| L-S2-02 | Nghiêm trọng | Trên macOS **engine tắt ngay lúc bật**: `fchmod on sockets is not supported on this platform` | Job `native (macos-26)` của PR #11, bài `crates/engine/tests/engine/` | S2 | Đã sửa (`create()` trong `server.rs`) |
| L-S2-03 | Trung bình | Màn hình làm việc **không có khay** (GNOME mặc định) thì không có chỗ nào để thoát ứng dụng hay bật khởi động cùng máy | Đọc mã: hai việc đó chỉ có ở menu khay. Cửa sổ vẫn mở lại được bằng cách mở ứng dụng lần nữa. Cần có trong màn hình cài đặt | S5 | Đã sửa (S5): cả hai việc có trong phần Cài đặt, mục "Chung" |
| L-S2-04 | Trung bình | Thông báo lúc nhấn, nhả F9 chỉ có tiếng Việt | `press()`, `release()` trong `dictation.rs`. Khung nổi sẽ thay các thông báo này | S3 | Đã sửa (S3): khung nổi thay thông báo, có hai ngôn ngữ |
| L-S2-05 | Cao | **Chữ sai mà không báo.** Trang bị đứng lâu thì hụt tiếng giữa câu, một từ bị đứt thành hai ("bon ba…" thành "bon bon ba…"). Engine biết (`gaps` lớn hơn 0) nhưng vẫn trả chữ như thể đúng cả câu | CI của PR #11, nhóm `claude`, commit `dda2bb7` và `048da9c`: hỏng ở **lượt đầu sau khi mở trang**, mỗi lần 1 lần hụt. Chạy lại đúng `048da9c` thì đạt, nên là lỗi chập chờn: 2 trong 8 lần chạy CI. Trên máy CI thường có lượt mở micro chậm, 352–653 ms thay vì 315, nhưng chậm không phải lần nào cũng hỏng. Chưa lặp lại được trên máy phát triển: 187 lượt (12, 4 và 2 nhân CPU) không hụt lần nào. **Bổ sung ở S3:** đã gặp một lần trên máy phát triển, nhóm `grok`, cũng lượt đầu và cũng 1 lần hụt ("bon ba bon" thành "bon ba ba bon"); chạy so ngay sau đó, bản sprint 2 và bản sprint 3 mỗi bên 93 lượt đều đủ chữ. Đừng báo mọi lần hụt: trên trang thật từng có 3 lần hụt trong 20 lượt mà không sai chữ ([11](../11-dut-tu-va-bo-dem-chromium.md)). Hai hướng: tự phát lại từ bản thu; hoặc nạp trước nhiều hơn cho lượt đầu, khi trang chưa học được độ trễ (`want` mặc định 140 ms) **Bổ sung ở S4:** gặp thêm một lần trên máy phát triển, nhóm `media_recorder`, lượt thứ hai, đệm đã ở mức cao nhất 240 ms mà vẫn hụt, lúc máy đang biên dịch. Nay câu sai thử lại được từ lịch sử, và `gaps` có trong số đo để biết ngoài đời hay gặp cỡ nào. **Nguyên nhân của mọi lần hỏng ở câu đầu:** đệm chỉ 60 ms, xem [11](../11-dut-tu-va-bo-dem-chromium.md), mục 9. Engine nay giữ đệm 240 ms cho câu đầu sau khi mở trang: 0/1342 câu hỏng, cách cũ 2/672. CI của `d6126c1` vẫn hỏng một câu đầu (nhóm `end_signal`), do trang đứng quá 240 ms: nay engine phát lại câu đó một lần. **Còn lại:** trang đứng quá 240 ms ở các câu sau, phải đổi `ext/page.js` **Gặp lại 28/12** (CI của PR #26, commit `8ef83dd`, không đổi mã chạy của ứng dụng): nhóm `grok`, 1/11 lượt, "nam" thành "nam nam"; chạy lại đúng commit đó thì đạt. | S5 | Đã sửa (S4: câu đầu; 0.28.0: chỗ hở ngắn đi). Trang đứng quá 200 ms vẫn có thể đứt từ |

## S3 phát hiện

| Mã | Mức | Lỗi | Bằng chứng, cách lặp lại | Giao cho | Trạng thái |
|---|---|---|---|---|---|
| L-S3-01 | Cao | Trả clipboard cũ 200 ms sau lần đọc cuối (cách của Handy) thì trang Chromium đang bận **vẫn dán ra nội dung cũ** | `cargo e2e paste`, trang bận 600 và 1500 ms: Chromium dò ngay sau 4 ms, đọc thật khi rảnh ([04](../04-kinh-nghiem.md)) | S3 | Đã sửa (S3) |
| L-S3-02 | Trung bình | Chữ **không vào ô nào mà vẫn coi như đã dán**, khi cửa sổ là trang web không có ô đang chọn: Chromium vẫn dò clipboard | Đọc nhật ký đọc clipboard lúc thử. Câu đó lấy lại được bằng `vbctl last`; lịch sử của S4 giải quyết hẳn | S4 | Đã sửa (S4): câu nào cũng lấy lại được từ lịch sử |
| L-S3-03 | Trung bình | Ứng dụng bị giết đột ngột thì `F9` **bị nuốt** tới khi mở lại ứng dụng hoặc nạp lại cấu hình Hyprland, vì lệnh gán vẫn còn | Đã thử với `SIGKILL`. Tắt thường, đăng xuất, `kill` đều trả phím | S3 | Đã sửa (S3): lệnh gán có hạn 15 giây, `Esc` 5 giây, còn chạy thì gia hạn |
| L-S3-04 | Thấp | Nhắc "Giữ phím trong lúc nói" ba lần **mỗi lần mở ứng dụng**, thay vì ba lần rồi thôi hẳn | Số lần nhắc chỉ nằm trong RAM. Cần chỗ ghi cài đặt mà S5 giữ | S5 | Đã sửa (S5): nhớ số lần trong tệp `hints-shown` |
| L-S3-05 | Trung bình | CI thỉnh thoảng đỏ vì **Chromium mở quá 30 giây**, dù mã không sai | PR #12: hai nhóm chạy đầu cùng hỏng, hai nhóm ngay sau cũng chậm hơn mọi lần 11–12 giây. Đĩa của máy CI mới tạo đọc lần đầu rất chậm | S3 | Đã sửa (S3): CI mở thử Chromium một lần trước khi thử, và lỗi này giờ kèm nhật ký của Chromium |

## S4 phát hiện

| Mã | Mức | Lỗi | Bằng chứng, cách lặp lại | Giao cho | Trạng thái |
|---|---|---|---|---|---|

## S5 phát hiện

| Mã | Mức | Lỗi | Bằng chứng, cách lặp lại | Giao cho | Trạng thái |
|---|---|---|---|---|---|
| L-S5-01 | Trung bình | ChatGPT **chưa đăng nhập**: lượt đầu ra đủ chữ, các lượt sau báo `PAGE_MICROPHONE_FAILED` | Chrome profile trống, extension 0.28.0, 27/12/2026: sau khi bấm nút, trang mất hơn 2 giây mới xin micro. Bản 0.27.0 còn không vào được ô nhập. Chưa thử khi đã đăng nhập | S5 | Đã sửa (0.28.1) |
| L-S5-02 | Thấp | Gemini trên profile mới tinh: lượt đầu mất khoảng 42 giây, các lượt sau bình thường | Cùng cách thử; bản 0.27.0 cũng 45 giây, nên không phải do bản mới | S5 | Không phải lỗi (chỉ thấy khi chưa đăng nhập, mà nay chưa đăng nhập thì không dùng, QD-17; chưa thấy trên trang đã đăng nhập) |
| L-S5-03 | Thấp | Bộ thử thỉnh thoảng không nối được `pw-cat` vào micro giả: `pw-link` báo "No such file or directory" | Gặp một lần ở nhóm `keys`. Nối 7.800 lần trong PipeWire riêng không lặp lại được, nên **chưa rõ nguyên nhân**. Nay nối lại trong 5 giây và ghi danh sách cổng ra kết quả để lần sau có bằng chứng. **Bổ sung 28/12:** nối thêm 2.824 lần có WirePlumber như trong bộ thử (587 lần lúc CPU tải nặng), vẫn không lần nào hụt. | S5 | Đã nhận: nối lại nên không làm hỏng lượt thử nữa |
| L-S5-04 | Cao | **Chữ của câu đã hủy nằm lại trong lịch sử**, dưới dạng bản nháp, tới 14 ngày. `PRIVACY.md` hứa là không giữ | Trang trả chữ dần (kiểu Claude): nói, hủy, rồi nói câu khác. Trang ghi nốt bản chữ cuối sau khi extension đã dọn ô nhập, nên lượt sau tưởng đó là chữ người dùng gõ dở. Lặp lại 3/3 bằng `cargo e2e mic`; có từ sprint 4 | S5 | Đã sửa (0.28.0) |
| L-S5-05 | Trung bình | Hoàn tác một câu vừa hủy thì **từ cuối bị cụt**, máy bận thì mất hẳn từ đó | Hủy là ngừng thu ngay, bỏ phần còn trong bộ đệm micro. Đo 40 bản thu: từ cuối còn 106–128 trong 140 ms, 40/40 đều cụt; có từ sprint 3 | S5 | Đã sửa |
| L-S5-06 | Trung bình | Gemini trên **Windows** nhiều khả năng không chạy khi cửa sổ bị ẩn: trang phải được vẽ, mà mọi cách ẩn đã thử đều làm Chrome ngừng vẽ | Đo trên máy Windows của CI, xem [04](../04-kinh-nghiem.md). Chưa thử với trang Gemini thật. **Cách ẩn mới:** đặt trên cùng và ló 4 px ở góc màn hình, trong viền trong suốt: 64 khung/giây kể cả khi ứng dụng khác phóng to che kín, cách cũ là 0 ([04](../04-kinh-nghiem.md)). Bài thử: `hidden_but_painted` trong `chat_windows.rs`. | S7 | Đã sửa (S8). Chưa thử với trang Gemini thật |
| L-S5-07 | Trung bình | **macOS:** đưa một trang chat ra trước thì một trang khác đang ẩn có lần đứng 1,12 giây. Bài thử `chat_windows` cho tối đa 0,6 giây | Một lần, job `native (macos-26, all)` của PR #19, 27/12/2026, Chrome. 17 lần đo ở các lượt trước chậm nhất 0,38 giây. **Chưa rõ** cả máy đứng hay chỉ trang ẩn; phép đo tách hai trường hợp đã viết nhưng chưa chạy được, GitHub không cấp máy macOS. Ngày 28/12 (PR #26) gặp thêm một dạng nhẹ hơn: Edge, trang ẩn trả lời 7 tin trong 2 giây (bài thử cần ít nhất 8), chậm nhất 0,27 giây; các lượt sau 14 tới 16 tin. **Bổ sung 28/12:** bài thử nay đo luôn nhịp của chính máy trong cùng 2 giây đó. Cả máy đứng thì đo lại, chỉ trang đứng thì vẫn hỏng, và nhật ký ghi cả hai số. | S7 | Đã nhận: chờ gặp lại với phép đo mới |

## S6 phát hiện

| Mã | Mức | Lỗi | Bằng chứng, cách lặp lại | Giao cho | Trạng thái |
|---|---|---|---|---|---|
| L-S6-01 | Cao | Bài thử cài/gỡ **báo ứng dụng còn chạy dù đã tắt**, nên `release.yml` đỏ và không tạo được bản phát hành | PR #20, commit `e4fbb6f`, job `test`. `pgrep` đếm cả xác `voice-bridge` (trạng thái Z) do `pnpm test:native` để lại, vì PID 1 của container CI không dọn. Lặp lại: chạy `pnpm test:native` rồi `test-lifecycle.sh` trong ảnh Arch của `release.yml`, PID 1 là `tail -f /dev/null` | S6 | Đã sửa (S6) |
| L-S6-02 | Thấp | `cargo e2e end_signal` hỏng chập chờn trên CI: bước "học, lượt 3" chốt bằng `endSignal` (182 ms) trong khi bài thử đợi `stillText`. Chữ vẫn đủ | 1 lần, job `e2e (end_signal …)` của PR #29 (commit `3dfff85`, ngày 29/12), PR chỉ sửa tài liệu. Lượt 1, 2 đúng như đợi. Theo `ext/page.js` thì phải học đủ 3 lần mới tin tín hiệu, nên có vẻ một lần học được đếm thêm. **Chưa rõ nguyên nhân**, chưa lặp lại trên máy. Trong các lượt CI đỏ gần đây không thấy lần nào giống | S6 | Mới |
| L-S6-03 | Thấp | **macOS Intel:** L-S9-02 gặp lại dù đã đợi 180 giây. Bước nối tiện ích của job `try (macos-x64)` hỏng: Chrome không trả lời cả cổng DevTools | 1 lần, PR #29 (commit `e9ae9f6`, ngày 29/12), PR chỉ sửa tài liệu. Cùng bước này đạt ở lượt dựng `v0.1.0` và ở commit ngay trước của PR. Khớp với việc Chrome đứng ở lần chạy đầu ([04](../04-kinh-nghiem.md)); chưa thử trên Mac Intel thật | S6 | Mới |

## S7 phát hiện

| Mã | Mức | Lỗi | Bằng chứng, cách lặp lại | Giao cho | Trạng thái |
|---|---|---|---|---|---|
| L-S7-01 | Thấp | **macOS:** `vbctl inspect` một trang trong cửa sổ ẩn không được trả lời, báo "trang không trả lời" sau 5 giây. **Chưa rõ nguyên nhân** | Một lần, job `macos` của PR #26, commit `cdb9af8`: hỏi ngay sau khi trang báo sẵn sàng; lúc bài thử dừng, engine báo extension không còn nối. Chưa lặp lại: các bản sau không hỏi ở thời điểm đó nữa, và ba lượt nói sau khi trang sẵn sàng đều đạt. **Lặp lại được 28/12** trên `macos-26-intel`: hỏi đúng lúc luồng chính của Chrome đang đứng thì không có trả lời, cùng lúc đó Chrome cũng không trả lời hệ thống. Lúc Chrome không đứng thì hỏi 2/2 lần đều được. | S7 | Không phải lỗi (macOS làm Chrome đứng; `inspect` báo không trả lời là đúng) |
| L-S7-02 | Trung bình | Bài thử đơn vị `a_sentence_cut_short_by_a_crash_can_be_recovered_after_restart` hỏng chập chờn trên **Windows** của CI, chặn việc gộp | 3 trong 11 lượt Windows của PR #26, ngày 28/12 (PR không đổi mã chạy). Backtrace: đợi `Overlay::Interrupted` mãi (`dictation/tests.rs:789`). **Nguyên nhân:** bài thử chụp lại đĩa sau `history.flush()`, mà `flush` chỉ đợi 1 giây (`LAST_WRITES`); đĩa chậm hơn thế thì bản chụp thiếu câu. Lặp lại được trên Linux: cho `Job::Begin` ngủ 1,5 giây thì hỏng đúng ở dòng đó. **Cách sửa đã thử:** thêm `b.history().await;` ngay sau `flush` (đợi hết hàng đợi ghi, không hạn giờ) thì đạt kể cả khi đĩa chậm | S4 | Đã sửa (`6c31b62`), người dùng yêu cầu S7 sửa |
| L-S7-03 | Cao | **Windows:** cửa sổ ứng dụng đang được chọn thì phím nói không chạy | Dùng thật trên Windows 11. Raw Input của `tao` làm hook bàn phím trong cùng tiến trình không được gọi | S7 | Đóng (`c9143ed`; người dùng thử lại trên máy thật, chưa có bài thử tự động) |
| L-S7-04 | Cao | **Trang chưa có quyền micro** thì hộp thoại xin quyền nằm trong cửa sổ ẩn: lượt nào cũng `PAGE_MICROPHONE_FAILED`, ứng dụng vẫn ghi sẵn sàng | Một máy Windows, ChatGPT và Grok | S7 | Đóng (`bf6fea6` tới extension 0.28.9; bài thử ở `tests/extension`, `pipeline.rs`; thử lại trên trang thật) |

## S8 phát hiện

| Mã | Mức | Lỗi | Bằng chứng, cách lặp lại | Giao cho | Trạng thái |
|---|---|---|---|---|---|
| L-S8-01 | Cao | **Mac Intel: cửa sổ chat vẫn nằm trước mặt người dùng** dù đã được "ẩn" | Job `try (macos-x64)` của PR #27, 2/2 lần chạy tới bước này đều hỏng: trang gửi tiếng đủ tám từ nhưng báo `visible`. Chrome còn đợi Dock diễn hoạt ảnh thu nhỏ, mà Dock không diễn xong. Nay dời ra ngoài màn hình trước rồi mới thu nhỏ, và bài thử hỏi thẳng hệ thống xem người dùng còn thấy cửa sổ không ([04](../04-kinh-nghiem.md)) | S8 | Đã sửa (S8): 6/6 lượt trên máy đó. Mac Intel thật chưa thử |
| L-S8-02 | Trung bình | **macOS:** trình duyệt đang bận thì bị coi là **không có cửa sổ nào**: cửa sổ có sẵn thành cửa sổ mới, cửa sổ còn mở thành đã đóng, và lệnh ẩn chỉ ra một lần rồi thôi | `chat_windows.rs` trên `macos-26-intel`: danh sách "có từ trước" ra rỗng dù cửa sổ đầu vẫn còn, rồi báo "không thấy cửa sổ mới" sau 20 giây. Nay hỏi hệ thống vẽ cửa sổ, và nhắc lại lệnh ẩn tới khi trình duyệt nghe | S8 | Đã sửa (S8). Trên máy đó trang thứ hai nay mở được, sau 24 giây; Chrome vẫn đứng ở lần chạy đầu, xem L-S9-02 |
| L-S8-03 | Trung bình | Bước nối tiện ích vào ứng dụng đã cài trên **Windows ARM** (`release.yml`, job `try`) có lần đợi đủ 180 giây vẫn không nối | Lượt `52285807492` của PR #27. Lặp lại trên 28 máy sạch: ở lần chạy đầu của Chrome, 1 lần không nối và 1 lần mất 63 giây; các lần chạy sau 74/74 đều nối. Lúc hỏng, tiện ích đã nạp, không bị tắt, nhưng Chrome không chạy service worker nào của nó, nên mã của ta chưa hề chạy. Trình duyệt ở đây là bản x64 chạy giả lập, vì Chrome for Testing không có bản ARM. Nay Chrome được chạy một lần trước rồi mới kiểm với profile mới, và khi hỏng thì in đủ chứng cứ. **Chưa biết** Chrome bản ARM thật có gặp không | S8 | Đã sửa bước kiểm (S8) |
| L-S8-04 | Trung bình | **macOS:** đang ở chính trình duyệt mà ứng dụng mở trang phải được vẽ (Gemini) thì **con trỏ sang ứng dụng dùng trước đó** và không quay về | `chat_windows.rs` trên Apple Silicon của CI, 4/4 lần, từ khi có bước thử này. Mã trả con trỏ không hề chạy: macOS tự chuyển, 0,2 tới 1,3 giây sau khi mở | S8 | Đã nhận |

## S9 phát hiện

| Mã | Mức | Lỗi | Bằng chứng, cách lặp lại | Giao cho | Trạng thái |
|---|---|---|---|---|---|
| L-S9-01 | Thấp | `cargo e2e locked_audio` hỏng chập chờn trên CI: bước "trang tự tải lại rồi phát lại, đủ chữ" nhận lỗi "tab đã đóng hoặc tải lại" thay vì chữ | 1 lần trên CI của PR #27 (commit `705d5cd`, ngày 28/12), chạy lại thì đạt. Trên máy chạy 6 lần đạt cả 6. **Nguyên nhân:** trang báo sắp tải lại, nhưng tiện ích còn gửi lại tình trạng cũ của nó, nên engine giao lượt phát lại cho trang sắp mất và hết lượt thử. Người dùng thật cũng gặp được. Lặp lại được bằng bài thử `a_page_that_dies_while_reloading_does_not_use_up_the_last_try`. Nay mất trang cũ thì thử lại trên trang mới. | S1 | Đã sửa (S8) |
| L-S9-02 | Thấp | Bước nối tiện ích vào ứng dụng đã cài trên `macos-26-intel` (`release.yml`, job `try`) hỏng vì sau 60 giây vẫn chưa nối | 2 lần liền ở lượt `52259607443`. Chạy riêng cùng bộ cài trên cùng loại máy thì nối sau khoảng 10 giây. Nguyên nhân chưa rõ. Đã nới thời gian đợi lên 180 giây và in nhật ký Chrome khi hỏng, để lần sau biết vì sao. **Nhiều khả năng do (28/12):** lần đầu Chrome chạy trên một máy Mac mới, macOS mở giả mọi menu của nó và đợi dịch vụ chia sẻ, nên Chrome đứng từ 50 giây tới hơn 2 phút ([04](../04-kinh-nghiem.md)). Bước này đúng là lần chạy đầu, mà chỉ đợi 60 giây. Suy ra từ các lần đo khác, chưa bắt được ngay ở bước này. | S6 | Đã sửa (đợi 180 giây) |
