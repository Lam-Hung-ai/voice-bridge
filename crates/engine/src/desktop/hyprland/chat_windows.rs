//! Mở, ẩn, đóng cửa sổ chat, và gửi phím thật vào cửa sổ đang ẩn. Qua `hyprctl`.

use super::super::{ChatWindow, ChatWindows, DesktopError, Result, WindowId};
use super::{Hyprland, active_window, address, dispatch, hypr, line};
use crate::chat_pages::host_in;
use serde_json::Value;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Màn hình ảo cho trang chỉ chạy khi được vẽ. Nhịp vẽ thấp, đặt xa mọi màn hình thật để con trỏ không đi lạc sang.
const OUTPUT: &str = "WEBSTT";
const HIDDEN: &str = "special:webstt";

/// Tên cửa sổ của các trình duyệt nhân Chromium, cả cửa sổ thường lẫn cửa sổ ứng dụng: `google-chrome`, `chrome-claude.ai__new-Default`,
/// `chromium`, `brave-browser`, `brave-grok.com__-Default`, `microsoft-edge`, `msedge-…`.
const BROWSERS: [&str; 5] = [
    "chrom",
    "google-chrome",
    "brave",
    "microsoft-edge",
    "msedge",
];

fn is_browser(client: &Value) -> bool {
    let class = client["class"].as_str().unwrap_or_default().to_lowercase();
    BROWSERS.iter().any(|name| class.starts_with(name))
}

/// Trình duyệt đặt tên cửa sổ ứng dụng theo địa chỉ: `<trình duyệt>-<tên miền>__<đường dẫn>-<profile>`.
/// Chạy qua XWayland thì tên chỉ có trình duyệt, nên đành nhận cửa sổ mới bất kỳ của nó.
fn shows(client: &Value, host: &str) -> bool {
    let class = client["class"].as_str().unwrap_or_default();
    is_browser(client)
        && (class.contains(&format!("-{host}__")) || client["xwayland"] == Value::Bool(true))
}

/// Quy tắc tạm cho đúng cửa sổ sắp mở: nó vào thẳng chỗ ẩn, không nháy lên và không giành focus của ô đang gõ.
/// Có tên nên đặt lại là thay cái cũ. Tắt ngay khi cửa sổ đã hiện, để không giấu nhầm cửa sổ người dùng tự mở.
struct SilentOpening;

impl SilentOpening {
    fn start(host: &str, place: &str) -> Result<Self> {
        let safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
        if !host.chars().all(safe) {
            return Err(DesktopError::Refused(format!("tên miền lạ: {host}")));
        }
        let host = host.replace('.', "[.]");
        rule(&format!(
            r#"enabled = true, match = {{ class = "^.+-{host}__.*$" }}, workspace = "{place} silent", no_initial_focus = true"#
        ))?;
        Ok(Self)
    }
}

impl Drop for SilentOpening {
    fn drop(&mut self) {
        if let Err(e) = rule("enabled = false") {
            log::warn!("chưa gỡ được quy tắc mở ngầm: {e}");
        }
    }
}

fn rule(settings: &str) -> Result<()> {
    let lua = format!(r#"hl.window_rule({{ name = "voice-bridge-chat", {settings} }})"#);
    match line("hyprctl", &["eval", &lua])? {
        ok if ok == "ok" => Ok(()),
        other => Err(DesktopError::Refused(other)),
    }
}

fn find(clients: &Value, address: &str) -> Option<Value> {
    let list = clients.as_array()?;
    list.iter().find(|c| c["address"] == address).cloned()
}

/// Cửa sổ còn đó và đúng là trình duyệt: Hyprland dùng lại mã của cửa sổ đã đóng.
fn ours(window: &WindowId) -> Result<&str> {
    let address = address(window)?;
    find(&hypr("clients"), address)
        .filter(is_browser)
        .map(|_| address)
        .ok_or_else(|| DesktopError::Refused(format!("cửa sổ {address} không còn")))
}

fn place_for(needs_frames: bool) -> Result<String> {
    if needs_frames {
        drawn_workspace()
    } else {
        Ok(HIDDEN.into())
    }
}

fn addresses(clients: &Value) -> Vec<String> {
    let list = clients.as_array().into_iter().flatten();
    list.filter_map(|c| c["address"].as_str().map(str::to_owned))
        .collect()
}

fn output_workspace() -> Option<String> {
    hypr("monitors")
        .as_array()?
        .iter()
        .find(|m| m["name"] == OUTPUT)
        .and_then(|m| m["activeWorkspace"]["name"].as_str().map(str::to_owned))
}

fn drawn_workspace() -> Result<String> {
    if let Some(ws) = output_workspace() {
        return Ok(ws);
    }
    let rule = format!(
        r#"hl.monitor({{ output = "{OUTPUT}", mode = "1280x800@15", position = "-20000x-20000", scale = 1 }})"#
    );
    line("hyprctl", &["eval", &rule])?;
    line("hyprctl", &["output", "create", "headless", OUTPUT])?;
    let end = Instant::now() + Duration::from_secs(2);
    while Instant::now() < end {
        if let Some(ws) = output_workspace() {
            return Ok(ws);
        }
        sleep(Duration::from_millis(50));
    }
    Err(DesktopError::Refused("không tạo được màn hình ảo".into()))
}

fn focus(window: Option<&WindowId>) -> Result<()> {
    match window {
        Some(w) => dispatch(&format!(
            r#"hl.dsp.focus({{ window = "address:{}" }})"#,
            address(w)?
        )),
        None => Ok(()),
    }
}

impl ChatWindows for Hyprland {
    fn press_key(&self, window: &WindowId, key: &str) -> Result<()> {
        let address = ours(window)?;
        if !key.chars().all(char::is_alphanumeric) {
            return Err(DesktopError::Refused(format!("phím lạ: {key}")));
        }
        dispatch(&format!(
            r#"hl.dsp.send_shortcut({{ mods = "", key = "{key}", window = "address:{address}" }})"#
        ))
    }

    fn open_chat(&self, chat: &ChatWindow<'_>) -> Result<WindowId> {
        let host = host_in(chat.url);
        let user = active_window();
        let before = addresses(&hypr("clients"));
        let place = chat.hidden.then(|| place_for(chat.needs_frames));
        let place = place.transpose()?;
        let silent = place
            .as_ref()
            .map(|place| SilentOpening::start(host, place));
        let _silent = silent.transpose().inspect_err(|e| {
            log::info!("không mở ngầm được, sẽ ẩn sau khi mở: {e}");
        });
        // Cửa sổ kiểu ứng dụng: Chrome không tính nó là cửa sổ duyệt web, nên người dùng tắt rồi mở lại Chrome vẫn được khôi phục tab cũ.
        let mut browser = Command::new(&chat.browser.program)
            .args(&chat.browser.args)
            .arg(format!("--profile-directory={}", chat.profile))
            .arg(format!("--app={}", chat.url))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            // Nếu trình duyệt đang tắt thì đây chính là trình duyệt người dùng sẽ dùng tiếp: tắt engine bằng Ctrl+C không được kéo nó theo.
            .process_group(0)
            .spawn()
            .map_err(|e| DesktopError::Command("trình duyệt", e))?;
        std::thread::spawn(move || browser.wait()); // không ai đợi thì nó thành tiến trình ma sau khi tắt
        let end = Instant::now() + Duration::from_secs(15); // Chrome chưa chạy sẵn thì lần đầu mất vài giây
        while Instant::now() < end {
            let clients = hypr("clients");
            let new = clients
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| shows(c, host))
                .find(|c| !before.iter().any(|b| c["address"] == **b));
            if let Some(new) = new {
                let window = new["address"].as_str().unwrap_or_default().to_owned();
                let hidden = |place: &String| new["workspace"]["name"] == **place;
                if place.as_ref().is_some_and(|place| !hidden(place)) {
                    self.hide_chat(&window, chat.needs_frames)?;
                    focus(user.as_ref())?;
                }
                return Ok(window);
            }
            sleep(Duration::from_millis(25));
        }
        Err(DesktopError::Refused("không thấy cửa sổ mới".into()))
    }

    fn hide_chat(&self, window: &WindowId, needs_frames: bool) -> Result<()> {
        let place = place_for(needs_frames)?;
        dispatch(&format!(
            r#"hl.dsp.window.move({{ workspace = "{place}", follow = false, window = "address:{}" }})"#,
            ours(window)?
        ))
    }

    fn show_chat(&self, window: &WindowId) -> Result<()> {
        let address = ours(window)?;
        let here = hypr("activeworkspace")["id"].as_i64();
        let here = here.ok_or_else(|| DesktopError::Refused("không biết đang ở đâu".into()))?;
        dispatch(&format!(
            r#"hl.dsp.window.move({{ workspace = "{here}", follow = false, window = "address:{address}" }})"#
        ))?;
        focus(Some(window))
    }

    fn is_open(&self, window: &WindowId) -> bool {
        ours(window).is_ok()
    }

    fn close_chat(&self, window: &WindowId) -> Result<()> {
        dispatch(&format!(
            r#"hl.dsp.window.close({{ window = "address:{}" }})"#,
            ours(window)?
        ))
    }

    fn release_hidden(&self) -> Result<()> {
        line("hyprctl", &["output", "remove", OUTPUT]).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Tên thật, đo ngày 27/12/2026 với Chrome, Chromium 159 và Brave trên Hyprland 0.57.2.
    #[test]
    fn windows_of_every_browser_are_recognised() {
        let client = |class: &str| json!({"class": class, "xwayland": false});
        for class in [
            "chrome-claude.ai__new-Default",
            "brave-claude.ai__new-Default",
            "msedge-claude.ai__new-Profile_1",
        ] {
            assert!(shows(&client(class), "claude.ai"), "{class}");
            assert!(!shows(&client(class), "grok.com"), "{class}");
        }
        for class in [
            "google-chrome",
            "chromium",
            "brave-browser",
            "microsoft-edge",
        ] {
            assert!(is_browser(&client(class)), "{class}");
            assert!(!shows(&client(class), "claude.ai"), "{class}");
        }
        for class in ["foot", "org.gnome.Nautilus", "synchrome", ""] {
            assert!(!is_browser(&client(class)), "{class}");
        }
        let old = json!({"class": "Google-chrome", "xwayland": true});
        assert!(
            shows(&old, "claude.ai"),
            "XWayland không cho biết trang nào"
        );
    }

    #[test]
    fn a_host_cannot_carry_lua() {
        for bad in ["a\" }) os.execute(\"", "a b", "a/b"] {
            assert!(SilentOpening::start(bad, HIDDEN).is_err(), "{bad}");
        }
    }
}
