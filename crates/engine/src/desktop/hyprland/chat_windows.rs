//! Mở, ẩn, đóng cửa sổ chat, và gửi phím thật vào cửa sổ đang ẩn. Qua `hyprctl`.

use super::super::{ChatWindow, ChatWindows, DesktopError, Result, WindowId};
use super::{Hyprland, active_window, address, dispatch, hypr, line};
use serde_json::Value;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Màn hình ảo cho trang chỉ chạy khi được vẽ. Nhịp vẽ thấp, đặt xa mọi màn hình thật để con trỏ không đi lạc sang.
const OUTPUT: &str = "WEBSTT";
const HIDDEN: &str = "special:webstt";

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

impl ChatWindows for Hyprland {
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
        let user = active_window();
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
}
