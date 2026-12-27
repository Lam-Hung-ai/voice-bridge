//! Nhóm `paste`: chữ vào đúng chỗ con trỏ, và clipboard của người dùng còn nguyên. Không cần engine: `vbctl insert` tự dán.
//! Cả đường từ phím tới chữ ở nhóm `keys`.

use crate::env::{Env, Place};
use crate::groups::Group;
use crate::nested::{self, focus, window};
use crate::{Res, pause};
use std::io::Write;
use std::process::Stdio;

/// Có dấu, ngoặc, ký tự đặc biệt của shell, chữ Hán, và dấu cách cuối.
const TEXT: &str = "Xin chào các bạn, đây là 'thử' \"dán\" $HOME; `ls` 好的 ";
const OLD: &str = "clipboard cũ của tôi";
/// Ảnh PNG một điểm.
const PICTURE: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x02\0\0\0\x90wS\xde\0\0\0\x0cIDAT\x08\xd7c\xf8\xcf\xc0\0\0\x03\x01\x01\0\xc9\xfe\x92\xef\0\0\0\0IEND\xaeB`\x82";

struct Desk<'a, 'b> {
    e: &'a Env<'b>,
    terminal: String,
    browser: String,
}

impl Desk<'_, '_> {
    fn copy(&self, kind: &str, data: &[u8]) -> Res {
        let mut child = self
            .e
            .cli
            .command("wl-copy")
            .args(["--type", kind])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(data)?;
        }
        child.wait()?;
        pause(100);
        Ok(())
    }

    fn clipboard(&self, kind: &str) -> Res<Vec<u8>> {
        let mut paste = self.e.cli.command("wl-paste");
        paste.args(["--no-newline", "--type", kind]);
        Ok(paste.stderr(Stdio::null()).output()?.stdout)
    }

    fn clipboard_text(&self) -> Res<String> {
        Ok(String::from_utf8_lossy(&self.clipboard("text/plain")?).into_owned())
    }

    /// Chữ vừa vào cửa sổ, rồi dọn để thử lần sau.
    fn received(&self, window: &str) -> Res<String> {
        pause(400);
        if window == self.terminal {
            let file = self.e.path("foot.txt");
            let text = std::fs::read_to_string(&file)?;
            std::fs::OpenOptions::new()
                .write(true)
                .open(&file)?
                .set_len(0)?;
            return Ok(text);
        }
        let text = self.e.js("paste", "box.value")?;
        self.e.js("paste", "box.value='';box.focus();0")?;
        Ok(text.as_str().unwrap_or_default().to_owned())
    }
}

pub fn pasting(e: &mut Env, group: &Group) -> Res {
    debug_assert!(group.place == Place::NestedDesktop);
    nested::open(e)?;
    // Trình lịch sử clipboard của Omarchy: đọc ngay mỗi lần clipboard đổi, và không được bị nhầm là ứng dụng đích.
    let history = e.path("history.txt");
    let watch = format!("exec wl-paste --type text --watch sh -c 'cat >> {history}'");
    e.spawn("history", &["sh", "-c", &watch])?;

    // `cat` nhận nguyên từng byte: chữ dán vào có kèm Enter là thấy ngay.
    let file = e.path("foot.txt");
    std::fs::write(&file, "")?;
    let reader = format!("stty raw -echo; exec cat >> {file}");
    e.spawn("foot", &["foot", "-c", "/dev/null", "sh", "-c", &reader])?;
    let terminal = window(e, "foot")?;
    let profile = format!("--user-data-dir={}", e.path("p"));
    let port = format!("--remote-debugging-port={}", e.devtools_port());
    e.spawn(
        "chrome",
        &[
            "chromium",
            "--ozone-platform=wayland",
            "--password-store=basic",
            &profile,
            "--no-first-run",
            &port,
            "--remote-allow-origins=*",
            &e.pages[0].1,
        ],
    )?;
    let browser = window(e, "chrom")?;
    nested::until("trang giả", || {
        e.js(
            "paste",
            "document.readyState==='complete'&&(box.focus(),true)",
        )
        .ok()
        .filter(|v| *v == true)
    })?;
    let d = Desk {
        e,
        terminal,
        browser,
    };

    for (place, window) in [("terminal", &d.terminal), ("Chromium", &d.browser)] {
        focus(e, window)?;
        d.copy("text/plain", OLD.as_bytes())?;
        let r = e.cli.run(&["insert", TEXT])?;
        let got = d.received(window)?;
        let note = if got == TEXT {
            r.out
        } else {
            format!("nhận {got:?} {}", r.err)
        };
        let name = format!("insert vào {place}: đúng chữ, không tự Enter");
        e.check(&name, got == TEXT, note);
        let now = d.clipboard_text()?;
        let name = format!("  {place}: trả lại clipboard cũ");
        e.check(&name, now == OLD, if now == OLD { "" } else { &now });
    }

    focus(e, &d.browser)?;
    d.copy("image/png", PICTURE)?;
    e.cli.run(&["insert", "a "])?;
    let (got, picture) = (d.received(&d.browser)?, d.clipboard("image/png")?);
    e.check(
        "clipboard cũ là ảnh thì ảnh còn nguyên",
        got == "a " && picture == PICTURE,
        format!("{got:?}, {}/{} byte", picture.len(), PICTURE.len()),
    );
    e.cli.tool("wl-copy", &["--clear"])?;
    pause(100);
    e.cli.run(&["insert", "b "])?;
    let (got, now) = (d.received(&d.browser)?, d.clipboard_text()?);
    e.check(
        "clipboard trống thì sau đó vẫn trống",
        got == "b " && now.is_empty(),
        format!("{got:?} {now:?}"),
    );

    // Trang bận hơn 1 giây rồi mới đọc clipboard: trả nội dung cũ theo giờ cố định thì nó dán ra nội dung cũ.
    for busy in [600, 1500] {
        d.copy("text/plain", OLD.as_bytes())?;
        e.js_forget(
            "paste",
            &format!("setTimeout(()=>{{const t=Date.now();while(Date.now()-t<{busy});}},60);0"),
        )?;
        pause(100);
        e.cli.run(&["insert", "chậm "])?;
        let got = d.received(&d.browser)?;
        pause(300);
        let now = d.clipboard_text()?;
        e.check(
            &format!("ứng dụng đọc chậm {busy} ms: vẫn ra đúng chữ, rồi mới trả clipboard cũ"),
            got == "chậm " && now == OLD,
            format!("{got:?} {now:?}"),
        );
    }

    // Không còn cửa sổ nào nhận phím.
    e.cli.tool(
        "hyprctl",
        &["dispatch", r#"hl.dsp.focus({ workspace = "9" })"#],
    )?;
    pause(300);
    d.copy("text/plain", OLD.as_bytes())?;
    let r = e.cli.run(&["insert", "không mất "])?;
    let now = d.clipboard_text()?;
    e.check(
        "không có ô nào nhận chữ: chữ ở lại clipboard, không mất",
        now == "không mất " && r.out.contains("clipboard"),
        format!("{now:?} {}", r.out),
    );
    Ok(())
}
