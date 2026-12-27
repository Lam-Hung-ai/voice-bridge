//! Nhóm `keys`: phím thật (bàn phím ảo của Wayland) đi qua Hyprland, engine thật, micro và trang chat giả, chữ ra ở terminal.

use crate::env::{Env, Place, tail};
use crate::groups::{Group, ends_like, plug_microphone, say_aloud};
use crate::nested::{self, active, configure, focus, window};
use crate::{Res, pause};
use serde_json::{Value, json};
use std::process::Stdio;
use std::time::{Duration, Instant};

const OLD: &str = "clipboard cũ của tôi";
/// Khóa màn hình bằng đúng giao thức mà Omarchy dùng, rồi tự mở.
const LOCK: &str = r#"
import QtQuick
import Quickshell
import Quickshell.Wayland
ShellRoot {
  WlSessionLock { id: lock; locked: true; WlSessionLockSurface { color: "black" } }
  Timer { interval: 1500; running: true; onTriggered: { lock.locked = false; Qt.quit() } }
}
"#;

pub struct Desk<'a, 'b> {
    pub e: &'a Env<'b>,
    typed: String,
}

/// Mở một terminal ghi lại từng ký tự nó nhận, và để nó giữ focus.
pub fn terminal<'a, 'b>(e: &'a Env<'b>) -> Res<(Desk<'a, 'b>, String)> {
    let typed = e.path("foot.txt");
    std::fs::write(&typed, "")?;
    // Mở để ghi nối: bài thử cắt tệp giữa chừng mà vẫn ghi đúng chỗ.
    let reader =
        format!("stty raw -echo; while IFS= read -rN1 c; do printf %s \"$c\" >> {typed}; done");
    e.spawn("foot", &["foot", "-c", "/dev/null", "bash", "-c", &reader])?;
    let terminal = window(e, "foot")?;
    focus(e, &terminal)?;
    Ok((Desk { e, typed }, terminal))
}

impl Desk<'_, '_> {
    /// `-P F9 -s 300 -p F9`: nhấn, giữ 300 ms, nhả.
    fn keys(&self, args: &str) -> Res {
        let args: Vec<&str> = args.split(' ').collect();
        self.e.cli.tool("wtype", &args).map(drop)
    }

    pub fn holding(&self, key: &str, ms: u64) -> Res<std::process::Child> {
        let mut wtype = self.e.cli.command("wtype");
        wtype.args(["-P", key, "-s", &ms.to_string(), "-p", key]);
        Ok(wtype.stdout(Stdio::null()).stderr(Stdio::null()).spawn()?)
    }

    pub fn state(&self) -> Res<Value> {
        self.e.ask(&json!({"op": "watch"}))
    }

    pub fn until(&self, what: &str, wanted: impl Fn(&Value) -> bool) -> Res<Value> {
        nested::until(what, || self.state().ok().filter(&wanted))
    }

    fn listening(&self) -> Res<bool> {
        Ok(!self.state()?["recording"].is_null())
    }

    /// Chữ tới terminal, đợi tối đa vài giây; rồi dọn để thử lần sau.
    pub fn received(&self, wait_ms: u64) -> Res<String> {
        let end = Instant::now() + Duration::from_millis(wait_ms);
        let mut text = String::new();
        while text.is_empty() && Instant::now() < end {
            pause(50);
            text = std::fs::read_to_string(&self.typed)?;
        }
        pause(150);
        text = std::fs::read_to_string(&self.typed)?;
        std::fs::write(&self.typed, "")?;
        Ok(text)
    }

    fn clipboard(&self, kind: &str) -> Res<String> {
        self.e.cli.tool("wl-paste", &["-n", "--type", kind])
    }

    fn copy(&self, text: &str) -> Res {
        self.e
            .cli
            .tool("wl-copy", &["--type", "text/plain", text])?;
        pause(100);
        Ok(())
    }
}

pub fn overlay(kind: &str) -> impl Fn(&Value) -> bool {
    move |state| state["overlay"]["kind"] == kind
}

pub fn key_is(status: &str) -> impl Fn(&Value) -> bool {
    move |state| state["talkKey"]["status"]["kind"] == status
}

pub fn talking(e: &mut Env, _: &Group) -> Res {
    nested::open(e)?;
    e.start_audio()?;
    pause(400);
    plug_microphone(e)?;
    e.unset("VOICE_BRIDGE_TALK_KEY"); // lấy phím từ tệp cài đặt, như người dùng thật
    e.write_settings(&json!({"talkKey": "F9"}))?;
    e.start_daemon()?;
    e.open_browser(Place::NestedDesktop, true)?;
    let (d, terminal) = terminal(e)?;
    let browser = window(e, "chrom")?;

    hold_to_talk(&d, &terminal, &browser)?;
    taps(&d)?;
    if e.suite.in_app {
        the_overlay_never_takes_the_focus(&d, &terminal)?;
    } else {
        e.say("    (không có khung nổi: chạy với --app để thử)");
    }
    cancelling(&d)?;
    focus(e, &terminal)?;
    moving_away(&d, &terminal, &browser)?;
    the_screen_locks(&d)?;
    focus(e, &terminal)?;
    the_key_belongs_to_someone_else(&d)?;
    another_key_is_chosen(&d)?;
    a_killed_engine_gives_everything_back(&d)
}

fn hold_to_talk(d: &Desk, terminal: &str, browser: &str) -> Res {
    let e = d.e;
    d.until("phím nói sẵn sàng", key_is("ready"))?;
    // Nội dung có nhiều định dạng, như khi chép từ trang web.
    let rich = "document.body.insertAdjacentHTML('beforeend','<p id=rich><b>đậm</b></p>'); document.activeElement?.blur(); getSelection().selectAllChildren(rich); 0";
    focus(e, browser)?;
    e.js("ok", rich)?;
    d.keys("-M ctrl -k c -m ctrl")?; // Wayland chỉ cho chép khi có phím bấm thật
    pause(300);
    focus(e, terminal)?;
    let rich_before = d.clipboard("text/html")?;
    for n in 0..3 {
        let mut held = d.holding("F9", 3200)?;
        let begun = Instant::now();
        d.until("khung nổi", overlay("listening"))?;
        let shown = begun.elapsed().as_millis();
        let mut said = say_aloud(e, 7, 40 + n)?;
        said.finish()?;
        held.wait()?;
        let released = Instant::now();
        let got = d.received(5000)?;
        let ok = ends_like(&said.text, got.trim_end()) && got.ends_with(' ');
        let note = format!(
            "{got:?} | {} | nghe sau {shown} ms, có chữ sau {} ms",
            said.text,
            released.elapsed().as_millis().saturating_sub(200),
        );
        e.check(
            &format!("giữ F9, nói, nhả: chữ vào terminal ({})", n + 1),
            ok,
            note,
        );
    }
    pause(2200); // terminal chỉ đọc một lần, nên nội dung cũ quay lại sau 2 giây
    let (html, text) = (d.clipboard("text/html")?, d.clipboard("text/plain")?);
    e.check(
        "clipboard cũ còn đủ mọi định dạng",
        !html.is_empty() && html == rich_before && text == "đậm",
        format!("{} | {text}", tail(&html, 60)),
    );
    Ok(())
}

fn taps(d: &Desk) -> Res {
    let e = d.e;
    let mut stuck = 0;
    for ms in [0, 0, 0, 5, 20, 80, 200] {
        d.keys(&format!("-P F9 -s {ms} -p F9"))?;
        pause(700);
        stuck += usize::from(d.listening()?);
    }
    let got = d.received(300)?;
    e.check(
        "chạm một cái, kể cả cực nhanh: micro đóng, không gõ ra gì",
        stuck == 0 && got.is_empty(),
        format!("kẹt {stuck}/7, {got:?}"),
    );
    d.keys("-P F9 -s 60 -p F9 -s 90 -P F9 -s 60 -p F9")?;
    let hands_free = |s: &Value| s["overlay"] == json!({"kind": "listening", "handsFree": true});
    d.until("nói rảnh tay", hands_free)?;
    let mut said = say_aloud(e, 7, 50)?;
    said.finish()?;
    let still = d.listening()?;
    d.keys("-P F9 -s 60 -p F9")?;
    let got = d.received(5000)?;
    e.check(
        "chạm hai lần: nghe rảnh tay, chạm nữa thì ra chữ",
        still && ends_like(&said.text, got.trim_end()),
        format!("{got:?} | {}", said.text),
    );
    Ok(())
}

/// Khung nổi đang hiện ở đâu, theo chính Hyprland.
fn shown_at(d: &Desk) -> Option<(i64, i64, i64, i64)> {
    let layers = d.e.cli.tool("hyprctl", &["layers", "-j"]).ok()?;
    let layers: Value = serde_json::from_str(&layers).ok()?;
    let monitors = layers.as_object()?.values();
    let levels = monitors.filter_map(|m| m["levels"].as_object());
    let mut all = levels.flat_map(|l| l.values().filter_map(Value::as_array).flatten());
    let ours = all.find(|l| l["namespace"] == "voice-bridge")?;
    let number = |name: &str| ours[name].as_i64();
    Some((number("x")?, number("y")?, number("w")?, number("h")?))
}

fn the_overlay_never_takes_the_focus(d: &Desk, terminal: &str) -> Res {
    const TIMES: usize = 50;
    let e = d.e;
    let (mut shown, mut hidden, mut focused) = (0, 0, 0);
    for _ in 0..TIMES {
        d.keys("-P F9 -s 20 -p F9")?;
        shown += usize::from(shown_at(d).is_some());
        focused += usize::from(active(e).as_deref() == Some(terminal));
        pause(560); // một cú chạm hết hạn sau 500 ms
        hidden += usize::from(shown_at(d).is_none());
        focused += usize::from(active(e).as_deref() == Some(terminal));
    }
    e.check(
        "khung nổi hiện và ẩn 50 lần: cửa sổ đang dùng không đổi",
        shown == TIMES && hidden == TIMES && focused == 2 * TIMES,
        format!(
            "hiện {shown}, ẩn {hidden}, đúng cửa sổ {focused}/{}",
            2 * TIMES
        ),
    );

    d.keys("-P F9 -s 60 -p F9 -s 90 -P F9 -s 60 -p F9")?;
    d.until("nói rảnh tay", overlay("listening"))?;
    d.keys("abc")?;
    let got = d.received(1000)?;
    e.check(
        "đang hiện khung nổi, gõ phím vẫn vào terminal",
        got == "abc",
        format!("{got:?}"),
    );
    let mut said = say_aloud(e, 7, 52)?;
    said.finish()?;
    let (x, y, w, h) = shown_at(d).ok_or("không thấy khung nổi")?;
    click(d, x + w - 47, y + h / 2)?; // nút ✓ ở bên phải
    let got = d.received(5000)?;
    e.check(
        "bấm ✓ trên khung nổi: ra chữ ở đúng cửa sổ đang dùng",
        ends_like(&said.text, got.trim_end()) && active(e).as_deref() == Some(terminal),
        format!("{got:?} | {}", said.text),
    );

    d.keys("-P F9 -s 60 -p F9 -s 90 -P F9 -s 60 -p F9")?;
    d.until("nói rảnh tay", overlay("listening"))?;
    pause(300);
    let (x, y, w, h) = shown_at(d).ok_or("không thấy khung nổi")?;
    click(d, x + w - 84, y + h / 2)?; // nút ✕ ngay bên trái nó
    let cancelled = d.until("đã hủy", overlay("cancelled"));
    e.check(
        "bấm ✕ trên khung nổi: hủy",
        cancelled.is_ok() && !d.listening()?,
        "",
    );
    d.received(300)?;
    Ok(())
}

/// Tọa độ theo màn hình của Hyprland riêng.
fn click(d: &Desk, x: i64, y: i64) -> Res {
    let to = format!("hl.dsp.cursor.move({{ x = {x}, y = {y} }})");
    d.e.cli.tool("hyprctl", &["dispatch", &to])?;
    pause(150);
    d.e.pointer()?.click()?;
    pause(150);
    Ok(())
}

fn cancelling(d: &Desk) -> Res {
    let e = d.e;
    d.keys("-P F9 -s 60 -p F9 -s 90 -P F9 -s 60 -p F9")?;
    let mut said = say_aloud(e, 7, 51)?;
    said.finish()?;
    d.keys("-k Escape")?;
    d.until("đã hủy", overlay("cancelled"))?;
    pause(600);
    let got = d.received(200)?;
    e.check(
        "Esc khi đang nghe: hủy, terminal không nhận Esc hay chữ nào",
        got.is_empty() && !d.listening()?,
        format!("{got:?}"),
    );
    d.keys("-k Escape")?;
    let got = d.received(1000)?;
    e.check(
        "hết nghe thì Esc trở về với ứng dụng",
        got == "\u{1b}",
        format!("{got:?}"),
    );
    e.cli.run(&["again"])?;
    let got = d.received(5000)?;
    e.check(
        "hoàn tác: câu vừa hủy thành chữ, không phải nói lại",
        ends_like(&said.text, got.trim_end()),
        format!("{got:?} | {}", said.text),
    );
    nested::until("phím sau khi nạp lại cấu hình", || {
        configure(e, "").ok()?;
        d.state().ok().filter(key_is("ready"))
    })?;
    d.keys("-P F9 -s 60 -p F9 -s 90 -P F9 -s 60 -p F9")?;
    let heard = d.until("nghe lại", overlay("listening"));
    d.keys("-k Escape")?;
    e.check(
        "cấu hình Hyprland nạp lại thì F9 vẫn dùng được",
        heard.is_ok(),
        "",
    );
    d.received(300)?;
    Ok(())
}

fn moving_away(d: &Desk, terminal: &str, browser: &str) -> Res {
    let e = d.e;
    d.copy(OLD)?;
    let mut held = d.holding("F9", 2600)?;
    let mut said = say_aloud(e, 5, 60)?;
    said.finish()?;
    held.wait()?;
    d.until("đang xử lý", overlay("processing"))?;
    focus(e, browser)?;
    let copied = json!({"kind": "notice", "notice": "copied"});
    let noticed = d.until("báo chữ ở clipboard", |s| s["overlay"] == copied);
    let (got, now) = (d.received(300)?, d.clipboard("text/plain")?);
    e.check(
        "đổi cửa sổ khi chờ chữ: không dán bừa, chữ ở clipboard, có báo",
        got.is_empty() && ends_like(&said.text, now.trim_end()) && noticed.is_ok(),
        format!("{got:?} {now:?}"),
    );
    focus(e, terminal)
}

fn the_screen_locks(d: &Desk) -> Res {
    let e = d.e;
    if e.cli.tool("quickshell", &["--version"]).is_err() {
        e.say("    (bỏ qua ca khóa màn hình: máy không có quickshell)");
        return Ok(());
    }
    let qml = e.path("lock.qml");
    std::fs::write(&qml, LOCK)?;
    d.keys("-P F9 -s 60 -p F9 -s 90 -P F9 -s 60 -p F9")?;
    d.until("nói rảnh tay", overlay("listening"))?;
    let mut said = say_aloud(e, 5, 61)?;
    said.finish()?;
    let before = active(e);
    e.spawn("lock", &["quickshell", "-n", "-p", &qml])?;
    let begun = Instant::now();
    let closed = d.until("micro đóng", |s| s["recording"].is_null());
    let took = begun.elapsed().as_millis();
    d.keys("-P F9 -s 60 -p F9")?;
    let opened = d.listening()?;
    pause(1800); // tự mở khóa
    let (got, now) = (d.received(300)?, d.clipboard("text/plain")?);
    e.check(
        "khóa màn hình khi đang nghe: micro đóng, chữ ở clipboard, không dán",
        closed.is_ok() && !opened && got.is_empty() && ends_like(&said.text, now.trim_end()),
        format!("đóng sau {took} ms; {got:?} {now:?}"),
    );
    e.check("mở khóa xong vẫn đúng cửa sổ cũ", active(e) == before, "");
    Ok(())
}

fn the_key_belongs_to_someone_else(d: &Desk) -> Res {
    let e = d.e;
    let mark = e.path("mine");
    let bind =
        format!(r#"hl.bind("F9", hl.dsp.exec_cmd("touch {mark}"), {{ description = "Của tôi" }})"#);
    configure(e, &bind)?;
    let state = d.until("biết phím đã có chủ", key_is("taken"))?;
    d.keys("-P F9 -s 400 -p F9")?;
    pause(300);
    let ran = std::path::Path::new(&mark).exists();
    e.check(
        "F9 đã được gán cho việc khác: không giành, nói rõ của ai",
        state["talkKey"]["status"]["by"] == "Của tôi" && ran && !d.listening()?,
        state["talkKey"].to_string(),
    );
    e.cli.run(&["press"])?;
    let mut said = say_aloud(e, 5, 62)?;
    said.finish()?;
    e.cli.run(&["release"])?;
    let got = d.received(5000)?;
    e.check(
        "khi đó gọi `vbctl press` và `release` vẫn nói được",
        ends_like(&said.text, got.trim_end()),
        format!("{got:?} | {}", said.text),
    );
    let mut stuck = 0;
    for ms in [0, 0, 0, 0, 10, 20, 40] {
        let pressed = e.cli.background(&["press"]);
        pause(ms);
        e.cli.run(&["release"])?;
        crate::env::join(pressed)?;
        pause(700);
        stuck += usize::from(d.listening()?);
    }
    e.check(
        "`press` và `release` gần như cùng lúc: micro không kẹt mở",
        stuck == 0,
        format!("kẹt {stuck}/7"),
    );
    configure(e, "")?;
    d.until("phím nói sẵn sàng lại", key_is("ready"))?;
    Ok(())
}

/// Đổi phím trong cài đặt: dùng được ngay, không phải mở lại ứng dụng, và phím cũ trở về với hệ thống.
fn another_key_is_chosen(d: &Desk) -> Res {
    let e = d.e;
    let choose = |key: &str| -> Res {
        e.write_settings(&json!({"talkKey": key}))?;
        let reply = e.ask(&json!({"op": "applySettings"}))?;
        if reply["type"] != "ok" {
            return Err(reply.to_string().into());
        }
        let ready = |s: &Value| s["talkKey"]["shortcut"] == key && key_is("ready")(s);
        d.until("phím mới sẵn sàng", ready).map(drop)
    };
    choose("Ctrl+Alt+K")?;
    d.received(100)?;
    let mut wtype = e.cli.command("wtype");
    wtype.args("-M ctrl -M alt -P k -s 2600 -p k -m alt -m ctrl".split(' '));
    let mut held = wtype.stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    let mut said = say_aloud(e, 5, 64)?;
    said.finish()?;
    held.wait()?;
    let got = d.received(5000)?;
    d.keys("-P F9 -p F9")?;
    let old = d.received(1000)?;
    e.check(
        "đổi phím nói lúc đang chạy: phím mới dùng được ngay, F9 trở về với ứng dụng",
        ends_like(&said.text, got.trim_end()) && old == "\u{1b}[20~" && !d.listening()?,
        format!("{got:?} | {} | {old:?}", said.text),
    );
    choose("F9")
}

fn a_killed_engine_gives_everything_back(d: &Desk) -> Res {
    let e = d.e;
    d.keys("-P F9 -s 60 -p F9 -s 90 -P F9 -s 60 -p F9")?;
    d.until("nói rảnh tay", overlay("listening"))?;
    let mut said = say_aloud(e, 5, 63)?;
    said.finish()?;
    pause(300); // từ cuối còn nằm trong bộ đệm của PipeWire, chưa tới engine
    e.stop_daemon("-KILL")?;
    let open = || {
        e.cli
            .tool("pw-link", &["-i"])
            .unwrap_or_default()
            .contains("pw-record")
    };
    let closed = nested::until("micro đóng", || (!open()).then_some(()));
    e.check(
        "engine bị giết khi đang nghe: micro đóng",
        closed.is_ok(),
        "",
    );
    d.received(100)?;
    pause(5200);
    d.keys("-k Escape")?;
    let got = d.received(1000)?;
    e.check(
        "và Esc tự trở về với ứng dụng",
        got == "\u{1b}",
        format!("{got:?}"),
    );
    pause(10_000); // F9 có hạn 15 giây
    d.keys("-P F9 -p F9")?;
    let got = d.received(1000)?;
    e.check(
        "rồi F9 cũng vậy, không bị nuốt mãi",
        got == "\u{1b}[20~",
        format!("{got:?}"),
    );
    e.write_settings(&json!({"talkKey": "F9", "overlayPosition": "top"}))?;
    e.start_daemon()?;
    e.wait_tabs()?;
    let again = d.until("phím nói sẵn sàng", key_is("ready"));
    e.check("bật lại engine thì F9 dùng được ngay", again.is_ok(), "");
    d.until("hỏi khôi phục", overlay("interrupted"))?;
    if e.suite.in_app {
        pause(300);
        let (x, y, w, h) = shown_at(d).ok_or("không thấy khung nổi")?;
        e.check(
            "chọn cạnh trên: khung nổi nằm ở cạnh trên",
            y == 40,
            format!("cách cạnh trên {y}"),
        );
        click(d, x + w - 95, y + h / 2)?; // nút "Khôi phục", ngay bên trái nút ✕
    } else {
        e.cli.run(&["again"])?;
    }
    let copied = json!({"kind": "notice", "notice": "copied"});
    d.until("báo chữ ở clipboard", |s| s["overlay"] == copied)?;
    let (got, now) = (d.received(300)?, d.clipboard("text/plain")?);
    e.check(
        "hỏi khôi phục câu đang nói dở: chữ nằm ở clipboard, không dán bừa",
        got.is_empty() && ends_like(&said.text, now.trim_end()),
        format!("{got:?} {now:?} | {}", said.text),
    );
    e.stop_daemon("-TERM")?;
    let binds = e.cli.tool("hyprctl", &["binds", "-j"])?;
    e.check(
        "tắt engine thì trả phím lại",
        !binds.contains("Voice bridge"),
        "",
    );
    Ok(())
}
