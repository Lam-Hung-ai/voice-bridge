//! Cửa sổ người dùng đang dùng, clipboard, dán chữ, thông báo. Qua `hyprctl`, `wl-clipboard`, `notify-send`.

use super::super::{DesktopError, Result, UserDesktop, WindowId};
use super::{Hyprland, active_window, dispatch, feed, line, output};
use crate::config::{beside, endpoint};
use std::thread::sleep;
use std::time::Duration;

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

impl UserDesktop for Hyprland {
    fn active_window(&self) -> Option<WindowId> {
        active_window()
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
