//! Phím nói trên GNOME: tiện ích giành phím và báo cả lúc nhấn lẫn lúc nhả, kèm giờ của đồng hồ đơn điệu.

use super::super::{KeyWatch, Tell, UserEvent};
use super::shell::{HelperProxy, NAME, Shell};
use crate::state::KeyStatus;
use futures_util::StreamExt;
use rustix::time::{ClockId, clock_gettime};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;
use voice_bridge_core::shortcut::Shortcut;
use zbus::Connection;

/// Tiện ích nào cho bản GNOME nào: GNOME đổi cách nạp mã ở bản 45.
const UUID: &str = "voice-bridge@lam-hung-ai.github.io";
const LEGACY_UUID: &str = "voice-bridge-legacy@lam-hung-ai.github.io";

pub struct Keys {
    shell: Shell,
    stop: Option<oneshot::Sender<()>>,
}

impl Keys {
    pub fn watch(shell: &Shell, talk: &Shortcut, tell: &Tell) -> Self {
        let (stop, stopped) = oneshot::channel();
        let (accelerator, release) = (accelerator(talk), release_keys(talk));
        let tell = Tell::clone(tell);
        shell.run(move |bus| {
            Box::pin(async move {
                if let Err(e) = listen(&bus, &accelerator, &release, &tell, stopped).await {
                    log::warn!("không nghe được phím qua GNOME Shell: {e}");
                    tell(UserEvent::KeyStatus(KeyStatus::Lost));
                    tell(UserEvent::Interrupted);
                }
            })
        });
        Self {
            shell: shell.clone(),
            stop: Some(stop),
        }
    }
}

impl KeyWatch for Keys {
    fn hold_cancel_key(&self, hold: bool) {
        self.shell.run(move |bus| {
            Box::pin(async move {
                let held = async { HelperProxy::new(&bus).await?.hold_cancel(hold).await };
                if let Err(e) = held.await {
                    log::warn!("chưa đổi được phím hủy: {e}");
                }
            })
        });
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(()); // bên nghe trả phím rồi mới thôi
        }
    }
}

async fn listen(
    bus: &Connection,
    accelerator: &str,
    release: &[u32],
    tell: &Tell,
    mut stopped: oneshot::Receiver<()>,
) -> zbus::Result<()> {
    let helper = HelperProxy::new(bus).await?;
    let mut talks = helper.receive_talk().await?;
    let mut cancels = helper.receive_cancel().await?;
    let dbus = zbus::fdo::DBusProxy::new(bus).await?;
    let mut owners = dbus
        .receive_name_owner_changed_with_args(&[(0, NAME)])
        .await?;
    grab(bus, &helper, accelerator, release, tell).await;
    loop {
        tokio::select! {
            _ = &mut stopped => break,
            Some(talk) = talks.next() => {
                let args = talk.args()?;
                let at = instant(args.monotonic_us);
                tell(if args.pressed { UserEvent::Press { at } } else { UserEvent::Release { at } });
            }
            Some(cancel) = cancels.next() => {
                tell(UserEvent::Cancel { at: instant(cancel.args()?.monotonic_us) });
            }
            Some(change) = owners.next() => {
                if change.args()?.new_owner().is_some() {
                    grab(bus, &helper, accelerator, release, tell).await;
                } else {
                    // Tiện ích bị tắt: lần nhả phím sẽ không bao giờ tới.
                    tell(UserEvent::KeyStatus(KeyStatus::NeedsExtension));
                    tell(UserEvent::Interrupted);
                }
            }
            else => break,
        }
    }
    let _ = helper.release_keys().await; // tiện ích đã tắt thì phím cũng đã được trả
    Ok(())
}

async fn grab(
    bus: &Connection,
    helper: &HelperProxy<'_>,
    accelerator: &str,
    release: &[u32],
    tell: &Tell,
) {
    let status = match helper.grab_talk_key(accelerator, release).await {
        Ok(true) => KeyStatus::Ready,
        Ok(false) => KeyStatus::Taken { by: "GNOME".into() },
        Err(e) => {
            log::info!("tiện ích GNOME chưa chạy: {e}");
            if let Err(e) = enable_extension(bus).await {
                log::warn!("không bật được tiện ích GNOME: {e}");
            }
            KeyStatus::NeedsExtension
        }
    };
    tell(UserEvent::KeyStatus(status));
}

/// Bật tiện ích của chính ta. GNOME chỉ biết tiện ích mới cài sau khi đăng nhập lại; lúc đó lệnh này có tác dụng, và tên của tiện
/// ích hiện lên D-Bus thì ta giành phím.
async fn enable_extension(bus: &Connection) -> zbus::Result<()> {
    let shell = zbus::Proxy::new(
        bus,
        "org.gnome.Shell",
        "/org/gnome/Shell",
        "org.gnome.Shell",
    )
    .await?;
    let version: String = shell.get_property("ShellVersion").await?;
    let major = version
        .split('.')
        .next()
        .and_then(|n| n.parse::<u32>().ok());
    let uuid = if major.is_some_and(|major| major < 45) {
        LEGACY_UUID
    } else {
        UUID
    };
    let extensions = zbus::Proxy::new(
        bus,
        "org.gnome.Shell",
        "/org/gnome/Shell",
        "org.gnome.Shell.Extensions",
    )
    .await?;
    let known: bool = extensions.call("EnableExtension", &(uuid,)).await?;
    log::info!("bật tiện ích GNOME {uuid}: {known}");
    Ok(())
}

/// Giờ theo đồng hồ đơn điệu của hệ thống đổi sang `Instant`.
fn instant(monotonic_us: u64) -> Instant {
    let at = Duration::from_micros(monotonic_us);
    let clock = Duration::try_from(clock_gettime(ClockId::Monotonic)).unwrap_or(at);
    let now = Instant::now();
    now.checked_sub(clock.saturating_sub(at)).unwrap_or(now)
}

/// Cách GTK ghi một tổ hợp phím: `<Super><Control>space`.
fn accelerator(shortcut: &Shortcut) -> String {
    let mut written = String::new();
    for (on, name) in [
        (shortcut.meta, "<Super>"),
        (shortcut.ctrl, "<Control>"),
        (shortcut.alt, "<Alt>"),
        (shortcut.shift, "<Shift>"),
    ] {
        if on {
            written.push_str(name);
        }
    }
    written.push_str(&match shortcut.key() {
        "Space" => "space".into(),
        "Enter" => "Return".into(),
        "Backspace" => "BackSpace".into(),
        "ScrollLock" => "Scroll_Lock".into(),
        "PageUp" => "Page_Up".into(),
        "PageDown" => "Page_Down".into(),
        key if key.len() == 1 => key.to_ascii_lowercase(),
        key => key.to_owned(),
    });
    written
}

/// Mã phím X (keysym) mà nhả ra là coi như nhả phím nói: phím chính và các phím bổ trợ của tổ hợp, cả trái lẫn phải.
fn release_keys(shortcut: &Shortcut) -> Vec<u32> {
    let key = shortcut.key();
    let mut keys = match key {
        "Space" => vec![0x20],
        "Tab" => vec![0xff09, 0xfe20],
        "Enter" => vec![0xff0d],
        "Backspace" => vec![0xff08],
        "Delete" => vec![0xffff],
        "Insert" => vec![0xff63],
        "Pause" => vec![0xff13],
        "ScrollLock" => vec![0xff14],
        "Home" => vec![0xff50],
        "Left" => vec![0xff51],
        "Up" => vec![0xff52],
        "Right" => vec![0xff53],
        "Down" => vec![0xff54],
        "PageUp" => vec![0xff55],
        "PageDown" => vec![0xff56],
        "End" => vec![0xff57],
        // Chữ cái và chữ số trùng mã ASCII; giữ Shift thì ra mã chữ hoa.
        one if one.len() == 1 => {
            let byte = one.as_bytes()[0];
            vec![
                u32::from(byte.to_ascii_lowercase()),
                u32::from(byte.to_ascii_uppercase()),
            ]
        }
        function => function
            .strip_prefix('F')
            .and_then(|n| n.parse::<u32>().ok())
            .map(|n| vec![0xffbe + n - 1])
            .unwrap_or_default(),
    };
    for (on, codes) in [
        (shortcut.meta, [0xffeb, 0xffec]),
        (shortcut.ctrl, [0xffe3, 0xffe4]),
        (shortcut.alt, [0xffe9, 0xffea]),
        (shortcut.shift, [0xffe1, 0xffe2]),
    ] {
        if on {
            keys.extend(codes);
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_are_written_the_way_gnome_reads_them() {
        let written = |text: &str| accelerator(&text.parse().unwrap());
        assert_eq!(written("F9"), "F9");
        assert_eq!(written("Ctrl+Alt+Space"), "<Control><Alt>space");
        assert_eq!(written("Super+Shift+K"), "<Super><Shift>k");
        assert_eq!(written("Ctrl+PageDown"), "<Control>Page_Down");
    }

    #[test]
    fn releasing_any_key_of_the_shortcut_ends_the_hold() {
        let keys = |text: &str| release_keys(&text.parse().unwrap());
        assert_eq!(keys("F9"), [0xffc6]);
        assert_eq!(keys("F24"), [0xffd5]);
        assert_eq!(keys("Ctrl+Space"), [0x20, 0xffe3, 0xffe4]);
        assert_eq!(keys("Alt+K"), [0x6b, 0x4b, 0xffe9, 0xffea]);
    }
}
