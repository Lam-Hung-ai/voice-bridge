//! Windows và macOS. **Chưa ai chạy thử trên máy thật**; mới biên dịch và chạy bài thử đơn vị trên máy của CI.
//!
//! Dán ở đây giữ chữ trên clipboard một khoảng cố định rồi mới trả nội dung cũ, thay vì đợi báo có người đọc như trên Linux.
//! Chromium luôn dò trước rồi mới đọc thật, nên có biết lúc đọc thì vẫn phải đợi thêm chừng ấy (docs/04, mục "Dán chữ").

use super::{
    ChatWindow, ChatWindows, DesktopError, KeyWatch, Result, Tell, UserDesktop, UserEvent, WindowId,
};
use crate::state::KeyStatus;
use clipboard_rs::{Clipboard, ClipboardContent, ClipboardContext, ContentFormat};
use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use handy_keys::{BlockingHotkeys, Hotkey, KeyEvent, KeyboardListener, Modifiers};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use voice_bridge_core::paste::MAYBE_A_PROBE;
use voice_bridge_core::shortcut::Shortcut;
use voice_bridge_native::session;

/// Có ứng dụng bỏ qua tổ hợp phím nhả quá nhanh.
const HOLD_PASTE_KEY: Duration = Duration::from_millis(50);
/// Bao lâu xem lại một lần quyền nghe phím, và phím có đang bị chặn không.
const CHECK_KEYS: Duration = Duration::from_secs(1);

const KEEP: [ContentFormat; 5] = [
    ContentFormat::Image, // phải đặt lại đầu tiên: trên Windows nó xóa những thứ đặt trước
    ContentFormat::Text,
    ContentFormat::Rtf,
    ContentFormat::Html,
    ContentFormat::Files,
];

fn refused(e: impl ToString) -> DesktopError {
    DesktopError::Refused(e.to_string())
}

fn lock<T>(slot: &Mutex<T>) -> MutexGuard<'_, T> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
pub struct Portable {
    pending: Arc<Mutex<Option<Pending>>>,
}

/// Chữ đang nằm trên clipboard để ứng dụng đích đọc.
struct Pending {
    ours: String,
    users: Vec<ClipboardContent>,
    until: Instant,
}

impl Pending {
    /// Người dùng vừa chép thứ khác thì để yên cho họ.
    fn restore(self, clipboard: &ClipboardContext) {
        if clipboard.get_text().is_ok_and(|now| now == self.ours) {
            let restored = if self.users.is_empty() {
                clipboard.clear()
            } else {
                clipboard.set(self.users)
            };
            if let Err(e) = restored {
                log::warn!("không trả lại được clipboard: {e}");
            }
        }
    }
}

/// Đặt `text` lên clipboard, gọi `press`, và hẹn trả nội dung cũ.
fn paste_with(
    pending: &Arc<Mutex<Option<Pending>>>,
    text: &str,
    press: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let clipboard = ClipboardContext::new().map_err(refused)?;
    let mut slot = lock(pending);
    // Lần dán trước chưa trả xong: nội dung của người dùng là thứ lần đó đang giữ.
    let users = match slot.take() {
        Some(old) if clipboard.get_text().is_ok_and(|now| now == old.ours) => old.users,
        _ => clipboard.get(&KEEP).unwrap_or_default(),
    };
    clipboard.set_text(text.to_owned()).map_err(refused)?;
    let until = Instant::now() + MAYBE_A_PROBE;
    let ours = text.to_owned();
    *slot = Some(Pending { ours, users, until });
    drop(slot);
    let pressed = press();
    let pending = Arc::clone(pending);
    thread::spawn(move || {
        thread::sleep(MAYBE_A_PROBE);
        // Có lần dán mới thì hạn đã dời, để lần đó lo.
        let due = lock(&pending).take_if(|p| p.until <= Instant::now());
        if let Some(due) = due
            && let Ok(clipboard) = ClipboardContext::new()
        {
            due.restore(&clipboard);
        }
    });
    pressed
}

fn press_paste() -> Result<()> {
    // Mã phím `V` theo vị trí, để dùng được cả khi đang gõ bằng bộ chữ khác.
    let (modifier, v) = if cfg!(target_os = "macos") {
        (Key::Meta, Key::Other(9))
    } else {
        (Key::Control, Key::Other(0x56))
    };
    let mut keyboard = Enigo::new(&Settings::default()).map_err(refused)?;
    keyboard.key(modifier, Direction::Press).map_err(refused)?;
    let pressed = keyboard.key(v, Direction::Press);
    thread::sleep(HOLD_PASTE_KEY);
    // Nhấn được hay không thì cũng phải nhả hết, nếu không phím bổ trợ kẹt lại.
    let released = keyboard.key(v, Direction::Release);
    keyboard
        .key(modifier, Direction::Release)
        .map_err(refused)?;
    pressed.and(released).map_err(refused)
}

impl UserDesktop for Portable {
    fn active_window(&self) -> Option<WindowId> {
        #[cfg(windows)]
        let active = session::active_window();
        #[cfg(target_os = "macos")]
        let active = session::active_app();
        active.map(|id| id.to_string())
    }

    fn locked(&self) -> bool {
        session::locked()
    }

    fn paste(&self, text: &str) -> Result<bool> {
        #[cfg(windows)]
        if session::active_window().is_some_and(session::refuses_our_keys) {
            log::warn!("cửa sổ đang dùng chạy quyền quản trị, Windows không cho dán vào đó");
            return Ok(false);
        }
        paste_with(&self.pending, text, press_paste).map(|()| true)
    }

    fn copy(&self, text: &str) -> Result<()> {
        lock(&self.pending).take(); // chữ này phải ở lại, đừng để lần dán trước xóa mất
        let clipboard = ClipboardContext::new().map_err(refused)?;
        clipboard.set_text(text.to_owned()).map_err(refused)
    }

    fn leave_clipboard(&self) {
        if let Some(pending) = lock(&self.pending).take()
            && let Ok(clipboard) = ClipboardContext::new()
        {
            pending.restore(&clipboard);
        }
    }

    fn watch_keys(&self, talk: &Shortcut, tell: &Tell) -> Result<Box<dyn KeyWatch>> {
        let talk = both_forms(&talk.to_string()).ok_or(DesktopError::Unsupported)?;
        let cancel = both_forms("Escape").ok_or(DesktopError::Unsupported)?;
        let held: BlockingHotkeys = Arc::new(Mutex::new(talk.into_iter().collect::<HashSet<_>>()));
        let stopping = Arc::new(AtomicBool::new(false));
        let keys = Keys {
            held: Arc::clone(&held),
            cancel,
            stopping: Arc::clone(&stopping),
        };
        let tell = Arc::clone(tell);
        thread::Builder::new()
            .name("keys".into())
            .spawn(move || listen(&held, talk[0], cancel[0], &stopping, &tell))
            .map_err(|e| DesktopError::Command("luồng nghe phím", e))?;
        Ok(Box::new(keys))
    }

    fn notify(&self, _: &str, _: &str, _: u32) -> Result<()> {
        Err(DesktopError::Unsupported) // ứng dụng có khung nổi; chỉ `vbctl serve` cần thông báo
    }

    fn dismiss_notification(&self) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
}

// ---------- phím ----------

/// macOS gắn cờ `Fn` vào chính các phím F1 tới F24 và phím mũi tên, nên cùng một phím có thể tới theo hai dạng.
fn both_forms(shortcut: &str) -> Option<[Hotkey; 2]> {
    let plain: Hotkey = shortcut.parse().ok()?;
    let with_fn = Hotkey::new(plain.modifiers | Modifiers::FN, plain.key).ok()?;
    Some([plain, with_fn])
}

fn matches(hotkey: Hotkey, event: &KeyEvent) -> bool {
    let modifiers = event.modifiers & !Modifiers::FN;
    event.key == hotkey.key && hotkey.modifiers.matches(modifiers)
}

struct Keys {
    /// Các tổ hợp không được tới ứng dụng khác. Đổi lúc nào cũng được.
    held: BlockingHotkeys,
    cancel: [Hotkey; 2],
    stopping: Arc<AtomicBool>,
}

impl KeyWatch for Keys {
    fn hold_cancel_key(&self, hold: bool) {
        let mut held = lock(&self.held);
        for hotkey in self.cancel {
            if hold {
                held.insert(hotkey);
            } else {
                held.remove(&hotkey);
            }
        }
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::Relaxed);
    }
}

fn keyboard_is_blocked() -> bool {
    #[cfg(target_os = "macos")]
    return session::keyboard_is_blocked();
    #[cfg(windows)]
    false
}

/// Chưa được phép thì đợi: người dùng cho phép xong là dùng được, không phải mở lại ứng dụng.
fn listen(
    held: &BlockingHotkeys,
    talk: Hotkey,
    cancel: Hotkey,
    stopping: &AtomicBool,
    tell: &Tell,
) {
    let mut status = None;
    let mut report = |new: KeyStatus| {
        if status.as_ref() != Some(&new) {
            log::info!("phím nói: {new:?}");
            tell(UserEvent::KeyStatus(new.clone()));
            status = Some(new);
        }
    };
    while !stopping.load(Ordering::Relaxed) {
        let keyboard = match KeyboardListener::new_with_blocking(Arc::clone(held)) {
            Ok(keyboard) => keyboard,
            Err(handy_keys::Error::AccessibilityNotGranted) => {
                report(KeyStatus::NeedsPermission);
                thread::sleep(CHECK_KEYS);
                continue;
            }
            Err(e) => {
                log::warn!("không nghe được bàn phím: {e}");
                report(KeyStatus::Unsupported);
                return;
            }
        };
        let mut talking = false;
        loop {
            if stopping.load(Ordering::Relaxed) {
                return;
            }
            match keyboard.recv_timeout(CHECK_KEYS) {
                Ok(event) => tell_key(&event, talk, cancel, &mut talking, held, tell),
                Err(handy_keys::Error::Timeout) => report(if keyboard_is_blocked() {
                    KeyStatus::Blocked
                } else {
                    KeyStatus::Ready
                }),
                Err(e) => {
                    log::warn!("mất kết nối với bàn phím: {e}");
                    report(KeyStatus::Lost);
                    tell(UserEvent::Interrupted);
                    break; // thử lại từ đầu
                }
            }
        }
        thread::sleep(CHECK_KEYS);
    }
}

fn tell_key(
    event: &KeyEvent,
    talk: Hotkey,
    cancel: Hotkey,
    talking: &mut bool,
    held: &BlockingHotkeys,
    tell: &Tell,
) {
    let at = Instant::now();
    if event.is_key_down && matches(talk, event) {
        *talking = true;
        tell(UserEvent::Press { at });
    } else if *talking && !event.is_key_down && event.key == talk.key {
        // Phím bổ trợ có thể đã nhả trước, nên lúc nhả chỉ xét phím chính.
        *talking = false;
        tell(UserEvent::Release { at });
    } else if event.is_key_down && matches(cancel, event) && lock(held).contains(&cancel) {
        tell(UserEvent::Cancel { at });
    }
}

// ---------- cửa sổ chat: chưa làm, xem docs/10, mục 3 ----------

impl ChatWindows for Portable {
    fn press_key(&self, _: &WindowId, _: &str) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn open_chat(&self, _: &ChatWindow<'_>) -> Result<WindowId> {
        Err(DesktopError::Unsupported)
    }
    fn hide_chat(&self, _: &WindowId, _: bool) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn show_chat(&self, _: &WindowId) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn is_open(&self, _: &WindowId) -> bool {
        false
    }
    fn close_chat(&self, _: &WindowId) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn release_hidden(&self) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use handy_keys::Key as Physical;

    fn event(key: Physical, modifiers: Modifiers, down: bool) -> KeyEvent {
        KeyEvent {
            modifiers,
            key: Some(key),
            is_key_down: down,
            changed_modifier: None,
        }
    }

    #[test]
    fn every_key_the_settings_accept_is_known_here() {
        for name in [
            "F1",
            "F9",
            "F24",
            "Insert",
            "Pause",
            "ScrollLock",
            "Ctrl+Space",
            "Ctrl+Tab",
            "Ctrl+Enter",
            "Ctrl+Backspace",
            "Ctrl+Delete",
            "Ctrl+Home",
            "Ctrl+End",
            "Ctrl+PageUp",
            "Ctrl+PageDown",
            "Ctrl+Up",
            "Ctrl+Down",
            "Ctrl+Left",
            "Ctrl+Right",
            "Super+K",
            "Alt+Shift+7",
        ] {
            let shortcut: Shortcut = name.parse().unwrap();
            assert!(both_forms(&shortcut.to_string()).is_some(), "{name}");
        }
    }

    #[test]
    fn keys_become_the_same_events_as_on_linux() {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&heard);
        let tell: Tell = Arc::new(move |event| {
            lock(&log).push(match event {
                UserEvent::Press { .. } => "press",
                UserEvent::Release { .. } => "release",
                UserEvent::Cancel { .. } => "cancel",
                _ => "other",
            });
        });
        let [talk, _] = both_forms("Ctrl+F9").unwrap();
        let [cancel, _] = both_forms("Escape").unwrap();
        let held: BlockingHotkeys = Arc::default();
        let mut talking = false;
        let mut hear = |key, modifiers, down| {
            tell_key(
                &event(key, modifiers, down),
                talk,
                cancel,
                &mut talking,
                &held,
                &tell,
            );
        };
        let (ctrl, none) = (Modifiers::CTRL_LEFT, Modifiers::empty());
        hear(Physical::F9, none, true); // thiếu Ctrl
        hear(Physical::F9, none, false);
        hear(Physical::Escape, none, true); // chưa nghe thì Esc không phải của ta
        hear(Physical::F9, ctrl | Modifiers::FN, true); // macOS gắn thêm Fn
        lock(&held).insert(cancel);
        hear(Physical::Escape, none, true);
        hear(Physical::F9, none, false); // nhả Ctrl trước rồi mới nhả F9
        assert_eq!(*lock(&heard), ["press", "cancel", "release"]);
    }

    /// Dùng clipboard thật của máy chạy bài thử, nên chỉ chạy trên máy của CI.
    #[test]
    fn the_old_clipboard_comes_back_after_a_paste() {
        if std::env::var_os("CI").is_none() {
            return;
        }
        let clipboard = ClipboardContext::new().unwrap();
        clipboard.set_text("cũ".into()).unwrap();
        let desktop = Portable::default();
        let mut read = String::new();
        paste_with(&desktop.pending, "mới", || {
            read = clipboard.get_text().unwrap_or_default();
            Ok(())
        })
        .unwrap();
        assert_eq!(read, "mới", "ứng dụng đích phải đọc được chữ vừa nói");
        thread::sleep(MAYBE_A_PROBE + Duration::from_millis(500));
        assert_eq!(clipboard.get_text().unwrap(), "cũ");

        // Người dùng chép thứ khác ngay sau khi dán: không được ghi đè lên.
        paste_with(&desktop.pending, "mới", || Ok(())).unwrap();
        clipboard.set_text("vừa chép".into()).unwrap();
        thread::sleep(MAYBE_A_PROBE + Duration::from_millis(500));
        assert_eq!(clipboard.get_text().unwrap(), "vừa chép");
    }
}
