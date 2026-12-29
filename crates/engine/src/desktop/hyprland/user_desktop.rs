//! Cửa sổ người dùng đang dùng, clipboard, dán chữ, phím, thông báo.

use super::super::{DesktopError, KeyWatch, Result, Tell, UserDesktop, WindowId};
use super::clipboard::Clipboard;
use super::keys::Keys;
use super::{Hyprland, active_window, dispatch, feed, hypr, line};
use crate::config::{beside, endpoint};
use serde_json::Value;
use std::sync::PoisonError;
use voice_bridge_core::shortcut::Shortcut;

const TEXT: &str = "text/plain;charset=utf-8";

impl Hyprland {
    fn clipboard(&self) -> Result<Clipboard> {
        let mut slot = self
            .clipboard
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(open) = slot.as_ref().filter(|c| !c.broken()) {
            return Ok(open.clone());
        }
        let new = Clipboard::connect()?;
        *slot = Some(new.clone());
        Ok(new)
    }
}

/// `universal_paste` của Omarchy tự chọn đúng phím cho terminal; Hyprland thường thì dùng Ctrl+V.
fn press_paste() -> Result<()> {
    dispatch("o.universal_paste").or_else(|_| {
        dispatch(r#"hl.dsp.send_shortcut({ mods = "CTRL", key = "V", window = "activewindow" })"#)
    })
}

/// Hyprland không báo thẳng là đang khóa, nhưng nói ra khi được hỏi vì sao một màn hình chưa được vẽ trực tiếp.
fn is_locked(monitors: &Value) -> bool {
    let blockers = |m: &Value| m["solitaryBlockedBy"].as_array().cloned();
    let mut monitors = monitors.as_array().into_iter().flatten();
    monitors.any(|m| blockers(m).into_iter().flatten().any(|b| b == "LOCK"))
}

impl UserDesktop for Hyprland {
    fn active_window(&self) -> Option<WindowId> {
        active_window()
    }

    fn locked(&self) -> bool {
        is_locked(&hypr("monitors"))
    }

    fn prepare_paste(&self) {
        match self.clipboard() {
            Ok(clipboard) => clipboard.copy_ahead(),
            Err(e) => log::warn!("chưa dùng được clipboard: {e}"),
        }
    }

    fn paste(&self, text: &str) -> Result<bool> {
        self.clipboard()?.paste(text, press_paste)
    }

    fn copy(&self, text: &str) -> Result<()> {
        feed("wl-copy", &["--type", TEXT], text.as_bytes())
    }

    fn leave_clipboard(&self) {
        let slot = self
            .clipboard
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some((kind, bytes)) = slot.as_ref().and_then(Clipboard::give_up) else {
            return;
        };
        // `wl-copy` để lại một tiến trình giữ clipboard thay ta.
        if let Err(e) = feed("wl-copy", &["--type", &kind], &bytes) {
            log::warn!("không trả lại được clipboard: {e}");
        }
    }

    fn watch_keys(&self, talk: &Shortcut, tell: &Tell) -> Result<Box<dyn KeyWatch>> {
        Ok(Box::new(Keys::watch(talk, tell)?))
    }

    fn notify(&self, title: &str, body: &str, millis: u32) -> Result<()> {
        let file = beside(&endpoint(), ".nid");
        let old = std::fs::read_to_string(&file).unwrap_or_default();
        let time = millis.to_string();
        let mut args = vec!["-a", "voice-bridge", "-p", "-t", &time];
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
    use serde_json::json;

    #[test]
    fn any_locked_monitor_means_locked() {
        let monitor = |blockers: Value| json!({"name": "x", "solitaryBlockedBy": blockers});
        let open = monitor(json!(["WINDOWED", "CANDIDATE"]));
        assert!(!is_locked(&json!([open])));
        assert!(!is_locked(&json!([monitor(Value::Null)])));
        assert!(
            !is_locked(&Value::Null),
            "không hỏi được thì đừng tự coi là khóa"
        );
        assert!(is_locked(&json!([
            open,
            monitor(json!(["NOTIFICATION", "LOCK"]))
        ])));
    }
}
