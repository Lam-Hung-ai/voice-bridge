//! Linux với Hyprland, qua `hyprctl`, `wl-clipboard` và `notify-send`.

use super::{ChatWindow, Desktop, DesktopError, Result, WindowId};
use crate::config::{beside, endpoint};
use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

pub struct Hyprland;

/// Màn hình ảo cho trang chỉ chạy khi được vẽ. Nhịp vẽ thấp, đặt xa mọi màn hình thật để con trỏ không đi lạc sang.
const OUTPUT: &str = "WEBSTT";
const HIDDEN: &str = "special:webstt";
const TEXT: &str = "text/plain;charset=utf-8";
/// Kiểu nội dung clipboard giữ lại được, ưu tiên từ trên xuống.
const KEEP: [&str; 6] = [
    "text/uri-list",
    "image/png",
    TEXT,
    "UTF8_STRING",
    "text/plain",
    "image/jpeg",
];

fn output(program: &'static str, args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| DesktopError::Command(program, e))?;
    Ok(out.stdout)
}

fn line(program: &'static str, args: &[&str]) -> Result<String> {
    Ok(String::from_utf8_lossy(&output(program, args)?)
        .trim()
        .to_owned())
}

fn feed(program: &'static str, args: &[&str], input: &[u8]) -> Result<()> {
    let fail = |e| DesktopError::Command(program, e);
    // Không nối stdout: `wl-copy` để lại một tiến trình giữ clipboard, nối ống là chờ nó mãi.
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(fail)?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input).map_err(fail)?;
    }
    child.wait().map_err(fail)?;
    Ok(())
}

fn hypr(what: &str) -> Value {
    output("hyprctl", &[what, "-j"])
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(Value::Null)
}

/// Chạy một lệnh Lua của Hyprland.
fn dispatch(lua: &str) -> Result<()> {
    match line("hyprctl", &["dispatch", lua])? {
        ok if ok == "ok" => Ok(()),
        other => Err(DesktopError::Refused(other)),
    }
}

/// Định danh cửa sổ đi vào mã Lua, nên chỉ nhận đúng dạng địa chỉ của Hyprland.
fn address(window: &WindowId) -> Result<&str> {
    let hex = window.strip_prefix("0x").unwrap_or_default();
    if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(window)
    } else {
        Err(DesktopError::Refused(format!("cửa sổ lạ: {window}")))
    }
}

fn is_browser(client: &Value) -> bool {
    let class = client["class"].as_str().unwrap_or_default();
    class.to_lowercase().contains("chrom")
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

impl Desktop for Hyprland {
    fn active_window(&self) -> Option<WindowId> {
        hypr("activewindow")["address"].as_str().map(str::to_owned)
    }

    fn paste(&self, text: &str) -> Result<()> {
        let types = line("wl-paste", &["--list-types"])?;
        let kept = KEEP
            .into_iter()
            .find(|k| types.lines().any(|t| t == *k))
            .map(|k| output("wl-paste", &["--no-newline", "--type", k]).map(|data| (k, data)))
            .transpose()?;
        feed("wl-copy", &["--sensitive", "--type", TEXT], text.as_bytes())?;
        // `universal_paste` của Omarchy tự chọn đúng phím cho terminal; Hyprland thường thì dùng Ctrl+V.
        if dispatch("o.universal_paste").is_err() {
            dispatch(
                r#"hl.dsp.send_shortcut({ mods = "CTRL", key = "V", window = "activewindow" })"#,
            )?;
        }
        sleep(Duration::from_millis(400)); // ứng dụng cần kịp đọc trước khi clipboard cũ quay lại
        match kept {
            Some((kind, data)) => feed("wl-copy", &["--type", kind], &data),
            None => line("wl-copy", &["--clear"]).map(drop),
        }
    }

    fn copy(&self, text: &str) -> Result<()> {
        feed("wl-copy", &["--type", TEXT], text.as_bytes())
    }

    fn press_key(&self, window: &WindowId, key: &str) -> Result<()> {
        let address = address(window)?;
        let clients = hypr("clients");
        let ours = clients
            .as_array()
            .into_iter()
            .flatten()
            .any(|c| c["address"] == address && is_browser(c));
        if !ours || !key.chars().all(char::is_alphanumeric) {
            return Err(DesktopError::Refused(format!("cửa sổ {address} không còn")));
        }
        dispatch(&format!(
            r#"hl.dsp.send_shortcut({{ mods = "", key = "{key}", window = "address:{address}" }})"#
        ))
    }

    fn open_chat(&self, chat: &ChatWindow<'_>) -> Result<WindowId> {
        let user = self.active_window();
        let before = addresses(&hypr("clients"));
        let mut command = chat
            .browser
            .unwrap_or("google-chrome-stable")
            .split_whitespace();
        // Cửa sổ kiểu ứng dụng: Chrome không tính nó là cửa sổ duyệt web, nên người dùng tắt rồi mở lại Chrome vẫn được khôi phục tab cũ.
        Command::new(command.next().unwrap_or_default())
            .args(command)
            .arg(format!("--profile-directory={}", chat.profile))
            .arg(format!("--app={}", chat.url))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| DesktopError::Command("trình duyệt", e))?;
        let end = Instant::now() + Duration::from_secs(15); // Chrome chưa chạy sẵn thì lần đầu mất vài giây
        while Instant::now() < end {
            let clients = hypr("clients");
            let new = clients
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| is_browser(c))
                .filter_map(|c| c["address"].as_str())
                .find(|a| !before.iter().any(|b| b == a));
            if let Some(new) = new.map(str::to_owned) {
                if chat.hidden {
                    self.hide_chat(&new, chat.needs_frames)?;
                    focus(user.as_ref())?;
                }
                return Ok(new);
            }
            sleep(Duration::from_millis(25));
        }
        Err(DesktopError::Refused("không thấy cửa sổ mới".into()))
    }

    fn hide_chat(&self, window: &WindowId, needs_frames: bool) -> Result<()> {
        let place = if needs_frames {
            drawn_workspace()?
        } else {
            HIDDEN.into()
        };
        dispatch(&format!(
            r#"hl.dsp.window.move({{ workspace = "{place}", follow = false, window = "address:{}" }})"#,
            address(window)?
        ))
    }

    fn close_chat(&self, window: &WindowId) -> Result<()> {
        dispatch(&format!(
            r#"hl.dsp.window.close({{ window = "address:{}" }})"#,
            address(window)?
        ))
    }

    fn release_hidden(&self) -> Result<()> {
        line("hyprctl", &["output", "remove", OUTPUT]).map(drop)
    }

    fn notify(&self, title: &str, body: &str, millis: u32) -> Result<()> {
        let file = beside(&endpoint(), ".nid");
        let old = std::fs::read_to_string(&file).unwrap_or_default();
        let time = millis.to_string();
        let mut args = vec!["-a", "webstt", "-p", "-t", &time];
        if !old.trim().is_empty() {
            args.extend(["-r", old.trim()]);
        }
        args.extend([title, body]);
        let id = line("notify-send", &args)?;
        std::fs::write(&file, id).map_err(|e| DesktopError::Command("ghi số thông báo", e))
    }

    fn dismiss_notification(&self) -> Result<()> {
        let file = beside(&endpoint(), ".nid");
        let Ok(id) = std::fs::read_to_string(&file) else {
            return Ok(());
        };
        line(
            "gdbus",
            &[
                "call",
                "--session",
                "--dest",
                "org.freedesktop.Notifications",
                "--object-path",
                "/org/freedesktop/Notifications",
                "--method",
                "org.freedesktop.Notifications.CloseNotification",
                id.trim(),
            ],
        )?;
        std::fs::remove_file(&file).map_err(|e| DesktopError::Command("xóa số thông báo", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_ids_cannot_carry_lua() {
        assert!(address(&"0x558976914d10".into()).is_ok());
        for bad in ["", "0x", "558976914d10", "0x1\" }) os.execute(\"", "0xzz"] {
            assert!(address(&bad.into()).is_err(), "{bad}");
        }
    }
}
