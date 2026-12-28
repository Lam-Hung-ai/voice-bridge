//! Linux với GNOME, như Ubuntu. Phím, clipboard, cửa sổ chỉ màn hình làm việc đụng tới được, nên việc đó nằm trong tiện ích GNOME
//! Shell (`gnome/` ở gốc kho); ở đây chỉ gọi nó qua D-Bus.

mod keys;
mod shell;

use super::{
    ChatWindow, ChatWindows, DesktopError, KeyWatch, Result, Tell, UserDesktop, WindowId,
    start_browser,
};
use crate::chat_pages::host_in;
use keys::Keys;
use shell::Shell;
use std::collections::HashSet;
use std::thread::sleep;
use std::time::{Duration, Instant};
use voice_bridge_core::shortcut::Shortcut;

/// Chờ cửa sổ mới lâu nhất chừng này.
const OPENING: Duration = Duration::from_secs(15);
const LOOK_AGAIN: Duration = Duration::from_millis(100);
/// Tên ứng dụng không chỉ ra trang nào, thì sau chừng này nhận cửa sổ trình duyệt mới duy nhất.
const UNNAMED_AFTER: Duration = Duration::from_secs(4);

/// Đầu tên của cửa sổ trình duyệt nhân Chromium, cả Wayland (`chrome-claude.ai__new-Default`) lẫn X11 (`Google-chrome`).
const BROWSERS: [&str; 5] = [
    "chrom",
    "google-chrome",
    "brave",
    "microsoft-edge",
    "msedge",
];

#[derive(Default)]
pub struct Gnome {
    shell: Shell,
}

struct Window {
    id: WindowId,
    app: String,
}

impl Window {
    fn is_browser(&self) -> bool {
        let lower = self.app.to_lowercase();
        lower
            .split(' ')
            .any(|name| BROWSERS.iter().any(|browser| name.starts_with(browser)))
    }

    /// Cửa sổ kiểu ứng dụng mang tên miền trong tên: `…-claude.ai__new-…` hay `claude.ai__new`.
    fn shows(&self, host: &str) -> bool {
        self.is_browser() && self.app.contains(&format!("{host}__"))
    }
}

impl Gnome {
    fn windows(&self) -> Result<Vec<Window>> {
        let listed = self
            .shell
            .call(|helper| Box::pin(async move { helper.windows().await }))?;
        Ok(listed
            .into_iter()
            .map(|(id, app, _title, _pid)| Window { id, app })
            .collect())
    }

    fn find(&self, window: &WindowId) -> Option<Window> {
        let windows = self.windows().ok()?;
        windows
            .into_iter()
            .find(|w| w.id == *window && w.is_browser())
    }

    fn expect_hidden(&self, host: &str, keep_drawing: bool) -> Result<()> {
        let host = host.to_owned();
        self.shell.call(move |helper| {
            Box::pin(async move { helper.expect_hidden(&host, keep_drawing).await })
        })
    }

    /// `false` của tiện ích: cửa sổ không còn.
    fn on_window(&self, window: &WindowId, done: Result<bool>) -> Result<()> {
        match done? {
            true => Ok(()),
            false => Err(DesktopError::Refused(format!("cửa sổ {window} không còn"))),
        }
    }

    fn wait_for_new(&self, before: &HashSet<WindowId>, host: &str) -> Result<WindowId> {
        let begun = Instant::now();
        while begun.elapsed() < OPENING {
            let new: Vec<Window> = self
                .windows()?
                .into_iter()
                .filter(|w| !before.contains(&w.id) && w.is_browser())
                .collect();
            if let Some(window) = new.iter().find(|w| w.shows(host)) {
                return Ok(window.id.clone());
            }
            if let [only] = new.as_slice()
                && begun.elapsed() > UNNAMED_AFTER
            {
                return Ok(only.id.clone());
            }
            sleep(LOOK_AGAIN);
        }
        Err(DesktopError::Refused("không thấy cửa sổ mới".into()))
    }
}

impl ChatWindows for Gnome {
    /// Không gửi được phím vào cửa sổ đang ẩn mà không đổi cửa sổ người dùng đang dùng.
    fn press_key(&self, _: &WindowId, _: &str) -> Result<()> {
        Err(DesktopError::Unsupported)
    }

    fn open_chat(&self, chat: &ChatWindow<'_>) -> Result<WindowId> {
        let host = host_in(chat.url);
        let before: HashSet<WindowId> = self.windows()?.into_iter().map(|w| w.id).collect();
        if chat.hidden {
            // Giấu ngay khi nó hiện ra, để không nháy lên và không giành focus của ô đang gõ.
            self.expect_hidden(host, chat.needs_frames)?;
        }
        let opened = start_browser(chat).and_then(|()| self.wait_for_new(&before, host));
        let window = match opened {
            Ok(window) => window,
            Err(e) => {
                // Đừng để tiện ích giấu nhầm cửa sổ người dùng tự mở sau đó.
                if chat.hidden
                    && let Err(left) = self.expect_hidden("", false)
                {
                    log::warn!("chưa bỏ được lời dặn giấu cửa sổ: {left}");
                }
                return Err(e);
            }
        };
        if chat.hidden {
            self.hide_chat(&window, chat.needs_frames)?;
        }
        Ok(window)
    }

    fn hide_chat(&self, window: &WindowId, needs_frames: bool) -> Result<()> {
        let id = window.clone();
        let done = self
            .shell
            .call(move |helper| Box::pin(async move { helper.hide(&id, needs_frames).await }));
        self.on_window(window, done)
    }

    fn show_chat(&self, window: &WindowId) -> Result<()> {
        let id = window.clone();
        let done = self
            .shell
            .call(move |helper| Box::pin(async move { helper.show(&id).await }));
        self.on_window(window, done)
    }

    fn is_open(&self, window: &WindowId) -> bool {
        self.find(window).is_some()
    }

    fn close_chat(&self, window: &WindowId) -> Result<()> {
        let id = window.clone();
        let done = self
            .shell
            .call(move |helper| Box::pin(async move { helper.close(&id).await }));
        self.on_window(window, done)
    }

    fn release_hidden(&self) -> Result<()> {
        Ok(()) // giấu ngay trên màn hình của người dùng, không dựng thêm gì để phải dọn
    }
}

impl UserDesktop for Gnome {
    fn active_window(&self) -> Option<WindowId> {
        let focused = self
            .shell
            .call(|helper| Box::pin(async move { helper.focused_window().await }));
        focused.ok().filter(|id| !id.is_empty())
    }

    fn locked(&self) -> bool {
        let locked = self
            .shell
            .call(|helper| Box::pin(async move { helper.locked().await }));
        locked.unwrap_or(false) // không hỏi được thì đừng tự coi là khóa
    }

    fn paste(&self, text: &str) -> Result<bool> {
        let text = text.to_owned();
        self.shell
            .call(move |helper| Box::pin(async move { helper.paste(&text).await }))
    }

    fn copy(&self, text: &str) -> Result<()> {
        let text = text.to_owned();
        self.shell
            .call(move |helper| Box::pin(async move { helper.copy(&text).await }))
    }

    fn watch_keys(&self, talk: &Shortcut, tell: &Tell) -> Result<Box<dyn KeyWatch>> {
        Ok(Box::new(Keys::watch(&self.shell, talk, tell)))
    }

    fn notify(&self, title: &str, body: &str, millis: u32) -> Result<()> {
        let (title, body) = (title.to_owned(), body.to_owned());
        self.shell
            .call(move |helper| Box::pin(async move { helper.notify(&title, &body, millis).await }))
    }

    fn dismiss_notification(&self) -> Result<()> {
        self.shell
            .call(|helper| Box::pin(async move { helper.dismiss().await }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chat_window_is_told_apart_from_the_users_windows() {
        let window = |app: &str| Window {
            id: "a.1".into(),
            app: app.into(),
        };
        assert!(window("chrome-claude.ai__new-Default").shows("claude.ai"));
        assert!(window("Google-chrome claude.ai__new").shows("claude.ai"));
        assert!(window("brave-grok.com__-Default").shows("grok.com"));
        assert!(!window("chrome-chatgpt.com__-Default").shows("claude.ai"));
        assert!(!window("org.gnome.TextEditor").is_browser());
        assert!(!window("code claude.ai__").is_browser());
    }
}
