//! Nhóm `dan`: chữ vào đúng chỗ con trỏ, và clipboard của người dùng còn nguyên. Engine ở đây là giả, để chọn được câu trả lời.

use crate::env::{Env, Place, Reply, tail};
use crate::groups::Group;
use crate::nested::{self, focus, window};
use crate::{Res, lock, pause};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::thread;

/// Có dấu, ngoặc, ký tự đặc biệt của shell, chữ Hán, và dấu cách cuối.
const TEXT: &str = "Xin chào các bạn, đây là 'thử' \"dán\" $HOME; `ls` 好的 ";
const OLD: &str = "clipboard cũ của tôi";
/// Ảnh PNG một điểm.
const PICTURE: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x02\0\0\0\x90wS\xde\0\0\0\x0cIDAT\x08\xd7c\xf8\xcf\xc0\0\0\x03\x01\x01\0\xc9\xfe\x92\xef\0\0\0\0IEND\xaeB`\x82";

/// Lệnh `stop` trả lời gì, sau bao nhiêu ms.
type Script = Arc<Mutex<(u64, Value)>>;

fn fake_engine(socket: &str) -> Res<Script> {
    let script = Script::default();
    let listener = UnixListener::bind(socket)?;
    let s = Arc::clone(&script);
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let s = Arc::clone(&s);
            thread::spawn(move || -> Res {
                let mut line = String::new();
                BufReader::new(stream.try_clone()?).read_line(&mut line)?;
                let request: Value = serde_json::from_str(&line)?;
                let mut answer = json!({"type": "ok"});
                if request["op"] == "stop" {
                    let (ms, reply) = lock(&s).clone();
                    pause(ms);
                    answer = reply;
                }
                writeln!(stream, "{answer}")?;
                Ok(())
            });
        }
    });
    Ok(script)
}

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

    fn notes(&self) -> String {
        let log = self.e.path("notify.log");
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        let _ = std::fs::remove_file(log);
        text.trim().to_owned()
    }

    fn press_and_release(&self) -> Res<Reply> {
        self.e.cli.run(&["press"])?;
        self.e.cli.run(&["release"])
    }
}

pub fn pasting(e: &mut Env, group: &Group) -> Res {
    debug_assert!(group.place == Place::NestedDesktop);
    let engine = fake_engine(&e.socket())?;
    let answer = |ms: u64, reply: Value| *lock(&engine) = (ms, reply);
    nested::open(e)?;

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

    let spoken = json!({"type": "result", "text": "câu nói thật"});
    answer(50, spoken.clone());
    focus(e, &d.terminal)?;
    d.copy("text/plain", OLD.as_bytes())?;
    d.notes();
    d.press_and_release()?;
    let (got, now, notes) = (d.received(&d.terminal)?, d.clipboard_text()?, d.notes());
    e.check(
        "press, release: chèn chữ kèm một dấu cách, đóng thông báo",
        got == "câu nói thật "
            && now == OLD
            && notes.contains("Đang nghe")
            && notes.contains("CloseNotification"),
        format!("{got:?} {now:?} {}", tail(&notes, 60)),
    );

    answer(1200, spoken);
    e.cli.run(&["press"])?;
    let release = e.cli.background(&["release"]);
    pause(500);
    focus(e, &d.browser)?;
    crate::env::join(release)?;
    let got = d.received(&d.terminal)? + &d.received(&d.browser)?;
    let (now, notes) = (d.clipboard_text()?, d.notes());
    e.check(
        "đổi cửa sổ khi chờ chữ: không dán bừa, chữ ở clipboard, có báo",
        got.is_empty() && now == "câu nói thật " && notes.contains("Cửa sổ đã đổi"),
        format!("{got:?} {now:?} {}", tail(&notes, 60)),
    );

    // Đúng như engine thật: `vbctl` xét mã, còn bản Python dự phòng chỉ biết xét câu.
    let error = |code: &str, e: &str| json!({"type": "error", "code": code, "error": e});
    answer(
        50,
        error("NO_SPEECH", "không có tiếng nói nào trong lượt này"),
    );
    d.copy("text/plain", OLD.as_bytes())?;
    d.press_and_release()?;
    let (got, now, notes) = (d.received(&d.browser)?, d.clipboard_text()?, d.notes());
    e.check(
        "im lặng thì không chèn, không báo lỗi",
        got.is_empty() && now == OLD && !notes.contains("Chưa ra chữ"),
        format!("{got:?} {now:?} {}", tail(&notes, 60)),
    );
    answer(50, error("PAGE_NOT_RESPONDING", "trang không phản hồi"));
    d.press_and_release()?;
    let (got, notes) = (d.received(&d.browser)?, d.notes());
    e.check(
        "trang lỗi thì báo và chỉ cách thử lại",
        got.is_empty() && notes.contains("Chưa ra chữ") && notes.contains("retry"),
        tail(&notes, 110),
    );
    Ok(())
}
