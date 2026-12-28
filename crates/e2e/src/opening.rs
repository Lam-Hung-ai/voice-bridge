//! Nhóm `opening`: engine tự mở trang chat trong trình duyệt thật, ngay lúc người dùng đang nói. Cửa sổ đó không được hiện ra, và
//! không được giành focus của ô đang gõ.

use crate::env::{Env, Place};
use crate::groups::{Group, ends_like, plug_microphone, say_aloud};
use crate::keys::{Desk, key_is, overlay, terminal};
use crate::nested::{self, until};
use crate::{Res, pause};
use serde_json::{Value, json};
use std::path::Path;

const HIDDEN: &str = "special:voice-bridge";

pub fn on_demand(e: &mut Env, _: &Group) -> Res {
    nested::open(e)?;
    e.start_audio()?;
    pause(400);
    plug_microphone(e)?;
    e.unset("VOICE_BRIDGE_TALK_KEY");
    e.write_settings(&json!({"talkKey": "F9"}))?;
    let browser = e.browser_command(Place::NestedDesktop, true).join(" ");
    e.set("VOICE_BRIDGE_SITES", &e.first_page()?);
    e.set("VOICE_BRIDGE_BROWSER", &browser);
    every_browser(e)?;

    e.start_daemon()?;
    let (d, terminal) = terminal(e)?;
    let watch = format!(
        "while :; do hyprctl activewindow -j | jq -r .address; sleep 0.02; done >> {}",
        e.path("focus.txt")
    );
    e.spawn("focus", &["bash", "-c", &watch])?;
    d.until("phím nói sẵn sàng", key_is("ready"))?;
    let opened = until("trang mở sẵn", || chat_window(e).ok().flatten())?;
    d.until("trang sẵn sàng", page_is("ready"))?;
    e.check(
        "bật engine: trang chat mở sẵn, nằm ở chỗ ẩn",
        opened["workspace"]["name"] == HIDDEN,
        opened["workspace"]["name"].to_string(),
    );
    speak_while_closed(&d, &opened)?;

    let focused = std::fs::read_to_string(e.path("focus.txt"))?;
    let elsewhere: Vec<&str> = focused.lines().filter(|w| *w != terminal).collect();
    e.check(
        "mở trang hai lần: ô đang gõ không mất focus lúc nào",
        focused.lines().count() > 100 && elsewhere.is_empty(),
        format!("{} lần xem, lệch {elsewhere:?}", focused.lines().count()),
    );
    Ok(())
}

/// Trình duyệt tắt hẳn, rồi người dùng nhấn phím.
fn speak_while_closed(d: &Desk, page: &Value) -> Res {
    let e = d.e;
    kill(e, page)?;
    d.until("trang đã đóng", page_is("closed"))?;
    pause(1500);
    let reopened = chat_window(e)?.is_some();
    e.check("trình duyệt tắt thì không tự mở lại ngay", !reopened, "");
    let mut held = d.holding("F9", 3200)?;
    d.until("đang nghe", overlay("listening"))?;
    let mut said = say_aloud(e, 7, 60)?;
    said.finish()?;
    held.wait()?;
    let state = d.state()?;
    let got = d.received(25_000)?;
    e.check(
        "nhấn phím khi trình duyệt đang tắt: trang tự mở, không mất chữ nào",
        ends_like(&said.text, got.trim_end()) && got.ends_with(' '),
        format!(
            "{got:?} | {} | lúc nhả phím: {}",
            said.text, state["overlay"]
        ),
    );
    Ok(())
}

/// Trình duyệt nào cũng phải mở ngầm được và đóng được đúng cửa sổ đó. Chrome bản chính thức không cho nạp extension từ dòng lệnh, nên
/// ở đây chỉ thử cửa sổ.
fn every_browser(e: &mut Env) -> Res {
    let ours = e.cli.vars.clone();
    for program in ["google-chrome-stable", "chromium", "brave"] {
        if !Path::new("/usr/bin").join(program).exists() {
            e.say(format!("    (máy này không có {program})"));
            continue;
        }
        let data = e.path(&format!("window-{program}"));
        e.set(
            "VOICE_BRIDGE_BROWSER",
            &format!("{program} --user-data-dir={data} --no-first-run --no-default-browser-check --password-store=basic --ozone-platform=wayland"),
        );
        e.start_daemon()?;
        let opened = until("cửa sổ chat", || chat_window(e).ok().flatten())?;
        pause(300);
        let place = chat_window(e)?.unwrap_or_default()["workspace"]["name"].clone();
        e.cli.run(&["close"])?;
        let closed = until("cửa sổ đóng", || match chat_window(e) {
            Ok(None) => Some(()),
            _ => None,
        });
        e.check(
            &format!("{program}: mở ngầm, rồi đóng đúng cửa sổ đó"),
            place == HIDDEN && closed.is_ok(),
            format!("{} ở {place}", opened["class"]),
        );
        e.stop_daemon("-TERM")?;
    }
    e.cli.vars = ours;
    Ok(())
}

fn page_is(status: &str) -> impl Fn(&Value) -> bool {
    move |state| state["sources"][0]["status"] == status
}

fn chat_window(e: &Env) -> Res<Option<Value>> {
    let clients: Vec<Value> = serde_json::from_str(&e.cli.tool("hyprctl", &["clients", "-j"])?)?;
    let chat = |c: &Value| {
        c["class"]
            .as_str()
            .is_some_and(|c| c.contains("localhost__"))
    };
    Ok(clients.into_iter().find(chat))
}

fn kill(e: &Env, window: &Value) -> Res {
    let pid = window["pid"].to_string();
    e.cli.tool("kill", &["-KILL", &pid]).map(drop)
}
