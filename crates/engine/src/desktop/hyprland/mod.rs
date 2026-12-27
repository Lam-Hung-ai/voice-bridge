//! Linux với Hyprland. Cửa sổ chat ở `chat_windows`; clipboard, phím, thông báo ở `user_desktop`, `clipboard`, `keys`; tệp này là phần gọi lệnh dùng chung.

mod chat_windows;
mod clipboard;
mod keys;
#[allow(clippy::all, clippy::pedantic, reason = "mã sinh tự động")]
mod protocol;
mod user_desktop;

use super::{DesktopError, Result, WindowId};
use clipboard::Clipboard;
use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::Mutex;

#[derive(Default)]
pub struct Hyprland {
    /// Chỉ nối khi cần dán lần đầu.
    clipboard: Mutex<Option<Clipboard>>,
}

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

fn active_window() -> Option<WindowId> {
    hypr("activewindow")["address"].as_str().map(str::to_owned)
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
