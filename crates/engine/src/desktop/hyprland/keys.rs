//! Phím nói và phím hủy trên Hyprland: ứng dụng tự gán lúc chạy, không sửa tệp cấu hình của người dùng.
//!
//! Phím được gán vào `hyprland_global_shortcuts_v1`, nên cả nhấn lẫn nhả tới thẳng đây kèm thời điểm, đúng thứ tự, kể cả khi
//! người dùng bấm thêm phím khác trong lúc giữ. Đã thử những gì, thấy gì: docs/04, mục "Phím trên Hyprland".

use super::super::{DesktopError, KeyWatch, Result, Tell, UserEvent};
use super::protocol::hyprland_global_shortcut_v1::{self as shortcut, HyprlandGlobalShortcutV1};
use super::protocol::hyprland_global_shortcuts_manager_v1::HyprlandGlobalShortcutsManagerV1;
use super::{hypr, line};
use crate::state::KeyStatus;
use rustix::time::{ClockId, clock_gettime};
use serde_json::Value;
use std::env;
use std::io::{BufRead, BufReader};
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};
use voice_bridge_core::shortcut::Shortcut;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_callback::{self, WlCallback};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};

const APP: &str = "voice-bridge";
/// Tên hiện trong danh sách phím của Omarchy, và để nhận ra lệnh gán của chính ta.
const TALK: &str = "Voice bridge: talk";
const CANCEL: &str = "Voice bridge: cancel";
/// Ứng dụng bị giết thì lệnh gán vẫn còn và nuốt phím của người dùng. Vì vậy mọi lệnh gán đều có hạn, còn dùng thì gia hạn.
const TALK_LEASE: Lease = Lease {
    ms: 15_000,
    renew: Duration::from_secs(5),
};
const CANCEL_LEASE: Lease = Lease {
    ms: 5000,
    renew: Duration::from_secs(2),
};

struct Lease {
    ms: u32,
    renew: Duration,
}

enum Order {
    /// Cấu hình vừa nạp lại: Hyprland quên hết những gì gán lúc chạy.
    Reloaded,
    HoldCancel(bool),
    Stop,
}

pub struct Keys {
    orders: Sender<Order>,
    worker: Option<thread::JoinHandle<()>>,
    /// Kết nối nghe sự kiện `configreloaded`.
    events: UnixStream,
    connection: Connection,
    queue: QueueHandle<Listener>,
    stopping: Arc<AtomicBool>,
}

impl Keys {
    pub fn watch(talk: &Shortcut, tell: &Tell) -> Result<Self> {
        let refused = |e: &dyn ToString| DesktopError::Refused(e.to_string());
        let connection = Connection::connect_to_env().map_err(|e| refused(&e))?;
        let (globals, mut wayland) =
            registry_queue_init::<Listener>(&connection).map_err(|e| refused(&e))?;
        let queue = wayland.handle();
        let manager: HyprlandGlobalShortcutsManagerV1 =
            globals.bind(&queue, 1..=1, ()).map_err(|e| refused(&e))?;
        for (id, key) in [("talk", Key::Talk), ("cancel", Key::Cancel)] {
            manager.register_shortcut(
                id.into(),
                APP.into(),
                "Voice bridge".into(),
                String::new(),
                &queue,
                key,
            );
        }
        let stopping = Arc::new(AtomicBool::new(false));
        let mut listener = Listener {
            tell: Arc::clone(tell),
            stopping: Arc::clone(&stopping),
        };
        wayland.roundtrip(&mut listener).map_err(|e| refused(&e))?;
        let events = UnixStream::connect(events_socket())
            .map_err(|e| DesktopError::Command("socket của Hyprland", e))?;
        let spawn = |name: &str, work: Box<dyn FnOnce() + Send>| {
            let thread = thread::Builder::new().name(name.into()).spawn(work);
            thread.map_err(|e| DesktopError::Command("luồng nghe phím", e))
        };

        spawn(
            "keys",
            Box::new(move || {
                while !listener.stopping.load(Ordering::Relaxed) {
                    if wayland.blocking_dispatch(&mut listener).is_err() {
                        (listener.tell)(UserEvent::KeyStatus(KeyStatus::Lost));
                        (listener.tell)(UserEvent::Interrupted);
                        return;
                    }
                }
            }),
        )?;
        let (orders, inbox) = channel();
        let (reader, reloaded) = (events.try_clone(), orders.clone());
        let reader = reader.map_err(|e| DesktopError::Command("socket của Hyprland", e))?;
        spawn(
            "keys-reload",
            Box::new(move || {
                for line in BufReader::new(reader)
                    .lines()
                    .map_while(std::io::Result::ok)
                {
                    if line.starts_with("configreloaded>>")
                        && reloaded.send(Order::Reloaded).is_err()
                    {
                        return;
                    }
                }
            }),
        )?;
        let (talk, tell) = (talk.clone(), Arc::clone(tell));
        let worker = spawn(
            "keys-bind",
            Box::new(move || keep_bound(&talk, &tell, &inbox)),
        )?;
        Ok(Self {
            orders,
            worker: Some(worker),
            events,
            connection,
            queue,
            stopping,
        })
    }
}

impl KeyWatch for Keys {
    fn hold_cancel_key(&self, hold: bool) {
        let _ = self.orders.send(Order::HoldCancel(hold)); // luồng kia chỉ dừng khi ta bỏ `Keys`
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        self.stopping.store(true, Ordering::Relaxed);
        // Xin một câu trả lời bất kỳ để luồng đang đợi tỉnh dậy và thấy `stopping`.
        self.connection.display().sync(&self.queue, ());
        let _ = self.connection.flush();
        let _ = self.events.shutdown(Shutdown::Both);
        let _ = self.orders.send(Order::Stop);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join(); // phải trả phím lại xong mới thôi
        }
    }
}

fn events_socket() -> PathBuf {
    let var = |name| env::var_os(name).unwrap_or_default();
    PathBuf::from(var("XDG_RUNTIME_DIR"))
        .join("hypr")
        .join(var("HYPRLAND_INSTANCE_SIGNATURE"))
        .join(".socket2.sock")
}

// ---------- gán phím ----------

fn keep_bound(talk: &Shortcut, tell: &Tell, inbox: &Receiver<Order>) {
    let mut status = None;
    let mut bind = || {
        let new = bind_talk(talk);
        if status.as_ref() != Some(&new) {
            log::info!("phím {talk}: {new:?}");
            tell(UserEvent::KeyStatus(new.clone()));
            status = Some(new.clone());
        }
        new == KeyStatus::Ready
    };
    let mut ours = bind();
    let mut holding = false;
    loop {
        let lease = if holding { CANCEL_LEASE } else { TALK_LEASE };
        match inbox.recv_timeout(lease.renew) {
            Ok(Order::Reloaded) => ours = bind(),
            Ok(Order::HoldCancel(hold)) => {
                holding = hold;
                if !hold {
                    run(&release("cancel"));
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Ok(Order::Stop) | Err(RecvTimeoutError::Disconnected) => {
                run(&format!("{} {}", release("talk"), release("cancel")));
                return;
            }
        }
        if ours {
            run(&hold("talk", &hyprland_keys(talk), TALK, &TALK_LEASE));
        }
        if holding && !is_taken("Escape", 0, CANCEL) {
            run(&hold("cancel", "Escape", CANCEL, &CANCEL_LEASE));
        }
    }
}

fn run(lua: &str) -> bool {
    match line("hyprctl", &["eval", lua]) {
        Ok(answer) if answer == "ok" => true,
        Ok(answer) => {
            log::warn!("Hyprland không nhận lệnh gán phím: {answer}");
            false
        }
        Err(e) => {
            log::warn!("không gán được phím: {e}");
            false
        }
    }
}

fn bind_talk(talk: &Shortcut) -> KeyStatus {
    if let Some(by) = taken_by(hyprland_key(talk), mask(talk), TALK) {
        run(&release("talk"));
        return KeyStatus::Taken { by };
    }
    // Bỏ cái cũ trước: lần chạy trước có thể chết khi đang dùng một phím khác.
    let hold = hold("talk", &hyprland_keys(talk), TALK, &TALK_LEASE);
    let lua = format!("{} {hold}", release("talk"));
    if run(&lua) {
        KeyStatus::Ready
    } else {
        KeyStatus::Unsupported
    }
}

/// Bỏ lệnh gán nếu có. Biến Lua còn đó tới khi cấu hình nạp lại, nên bỏ được cả cái của lần chạy trước.
fn release(name: &str) -> String {
    format!(
        "voice_bridge = voice_bridge or {{}} if voice_bridge.{name} then pcall(function() voice_bridge.{name}:remove() end) voice_bridge.{name} = nil end"
    )
}

/// Gán nếu chưa gán, và dời hạn. Lua đếm số lần dời: chỉ hẹn giờ mới nhất mới được bỏ lệnh gán.
fn hold(name: &str, keys: &str, description: &str, lease: &Lease) -> String {
    let (ms, drop) = (lease.ms, release(name));
    format!(
        r#"voice_bridge = voice_bridge or {{}}
        if not voice_bridge.{name} then voice_bridge.{name} = hl.bind("{keys}", hl.dsp.global("{APP}:{name}"), {{ description = "{description}" }}) end
        voice_bridge.{name}_lease = (voice_bridge.{name}_lease or 0) + 1
        local mine = voice_bridge.{name}_lease
        hl.timer(function() if voice_bridge.{name}_lease == mine then {drop} end end, {{ timeout = {ms}, type = "oneshot" }})"#
    )
}

fn is_taken(key: &str, mask: u64, ours: &str) -> bool {
    taken_by(key, mask, ours).is_some()
}

/// Ai đang dùng tổ hợp này, trừ lệnh gán của chính ta.
fn taken_by(key: &str, mask: u64, ours: &str) -> Option<String> {
    owner(&hypr("binds"), key, mask, ours)
}

fn owner(binds: &Value, key: &str, mask: u64, ours: &str) -> Option<String> {
    let text = |bind: &Value, name: &str| bind[name].as_str().unwrap_or_default().to_owned();
    let bind = binds.as_array()?.iter().find(|bind| {
        text(bind, "key").eq_ignore_ascii_case(key)
            && bind["modmask"] == mask
            && text(bind, "submap").is_empty()
            && text(bind, "description") != ours
    })?;
    let description = text(bind, "description");
    Some(if description.is_empty() {
        text(bind, "dispatcher")
    } else {
        description
    })
}

fn mask(s: &Shortcut) -> u64 {
    let bits = [(s.shift, 1), (s.ctrl, 4), (s.alt, 8), (s.meta, 64)];
    bits.iter().filter(|(on, _)| *on).map(|(_, bit)| bit).sum()
}

/// Tên phím theo cách gọi của xkb.
fn hyprland_key(s: &Shortcut) -> &str {
    match s.key() {
        "Space" => "space",
        "Enter" => "Return",
        "Backspace" => "BackSpace",
        "PageUp" => "Prior",
        "PageDown" => "Next",
        "ScrollLock" => "Scroll_Lock",
        same => same,
    }
}

fn hyprland_keys(s: &Shortcut) -> String {
    let names = [
        (s.meta, "SUPER"),
        (s.ctrl, "CTRL"),
        (s.alt, "ALT"),
        (s.shift, "SHIFT"),
    ];
    let mut keys: Vec<&str> = names
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, n)| *n)
        .collect();
    keys.push(hyprland_key(s));
    keys.join(" + ")
}

// ---------- nhận phím ----------

#[derive(Clone, Copy)]
enum Key {
    Talk,
    Cancel,
}

struct Listener {
    tell: Tell,
    stopping: Arc<AtomicBool>,
}

/// Giờ của Hyprland là đồng hồ đều của hệ thống, cùng đồng hồ với `Instant`.
fn instant(seconds_high: u32, seconds_low: u32, nanos: u32) -> Instant {
    let seconds = (u64::from(seconds_high) << 32) | u64::from(seconds_low);
    let at = Duration::new(seconds, nanos.min(999_999_999));
    let clock = clock_gettime(ClockId::Monotonic);
    let clock = Duration::try_from(clock).unwrap_or(at);
    let now = Instant::now();
    now.checked_sub(clock.saturating_sub(at)).unwrap_or(now)
}

impl Dispatch<HyprlandGlobalShortcutV1, Key> for Listener {
    fn event(
        listener: &mut Self,
        _: &HyprlandGlobalShortcutV1,
        event: shortcut::Event,
        key: &Key,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        (listener.tell)(match (key, event) {
            (
                Key::Talk,
                shortcut::Event::Pressed {
                    tv_sec_hi,
                    tv_sec_lo,
                    tv_nsec,
                },
            ) => UserEvent::Press {
                at: instant(tv_sec_hi, tv_sec_lo, tv_nsec),
            },
            (
                Key::Talk,
                shortcut::Event::Released {
                    tv_sec_hi,
                    tv_sec_lo,
                    tv_nsec,
                },
            ) => UserEvent::Release {
                at: instant(tv_sec_hi, tv_sec_lo, tv_nsec),
            },
            (
                Key::Cancel,
                shortcut::Event::Pressed {
                    tv_sec_hi,
                    tv_sec_lo,
                    tv_nsec,
                },
            ) => UserEvent::Cancel {
                at: instant(tv_sec_hi, tv_sec_lo, tv_nsec),
            },
            (Key::Cancel, shortcut::Event::Released { .. }) => return,
        });
    }
}

delegate_noop!(Listener: ignore HyprlandGlobalShortcutsManagerV1);

impl Dispatch<WlCallback, ()> for Listener {
    fn event(
        _: &mut Self,
        _: &WlCallback,
        _: wl_callback::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Listener {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_shortcut_becomes_the_names_hyprland_uses() {
        for (written, keys, bits) in [
            ("F9", "F9", 0),
            ("Super+Ctrl+Space", "SUPER + CTRL + space", 68),
            ("Alt+Shift+PageUp", "ALT + SHIFT + Prior", 9),
        ] {
            let shortcut: Shortcut = written.parse().unwrap();
            assert_eq!(hyprland_keys(&shortcut), keys);
            assert_eq!(mask(&shortcut), bits);
        }
    }

    /// Phím người dùng đã gán cho việc khác thì không được giành.
    #[test]
    fn a_key_already_in_use_is_noticed_but_our_own_is_not() {
        let bind = |key: &str, mask: u64, description: &str| {
            json!({"key": key, "modmask": mask, "submap": "", "description": description,
                "dispatcher": "HL.Dispatcher(exec_cmd)"})
        };
        let other_submap =
            json!({"key": "F9", "modmask": 0, "submap": "resize", "description": "x"});
        let owner_of = |binds: Vec<Value>| owner(&Value::Array(binds), "F9", 0, TALK);
        assert_eq!(owner_of(vec![]), None);
        assert_eq!(owner_of(vec![bind("F9", 64, "x"), other_submap]), None);
        assert_eq!(owner_of(vec![bind("F9", 0, TALK)]), None);
        let both = vec![bind("F9", 0, TALK), bind("f9", 0, "Của tôi")];
        assert_eq!(owner_of(both).as_deref(), Some("Của tôi"));
        let unnamed = owner_of(vec![bind("F9", 0, "")]);
        assert_eq!(unnamed.as_deref(), Some("HL.Dispatcher(exec_cmd)"));
    }
}
