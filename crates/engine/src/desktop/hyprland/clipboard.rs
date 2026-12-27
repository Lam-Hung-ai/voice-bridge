//! Clipboard qua giao thức Wayland `ext-data-control`.
//!
//! Tự làm chủ clipboard thay vì gọi `wl-copy`, vì chỉ chủ clipboard mới biết **lúc nào có người đọc**. Nhờ vậy nội dung cũ được trả
//! lại đúng lúc, với đủ mọi định dạng, dù ứng dụng đích đọc nhanh hay chậm.

use super::super::{DesktopError, Result};
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use rustix::pipe::{PipeFlags, pipe_with};
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};
use voice_bridge_core::paste::{MAYBE_A_PROBE, PasteWatch, UNREAD};
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, delegate_noop, event_created_child,
};
use wayland_protocols::ext::data_control::v1::client::ext_data_control_device_v1::{
    self as device, ExtDataControlDeviceV1 as Device,
};
use wayland_protocols::ext::data_control::v1::client::ext_data_control_manager_v1::ExtDataControlManagerV1 as Manager;
use wayland_protocols::ext::data_control::v1::client::ext_data_control_offer_v1::{
    self as offer, ExtDataControlOfferV1 as Offer,
};
use wayland_protocols::ext::data_control::v1::client::ext_data_control_source_v1::{
    self as source, ExtDataControlSourceV1 as Source,
};

/// Các tên mà ứng dụng dùng để xin chữ thường.
const TEXT_TYPES: [&str; 5] = [
    "text/plain;charset=utf-8",
    "text/plain",
    "UTF8_STRING",
    "STRING",
    "TEXT",
];
/// Trình lịch sử clipboard thấy dấu này thì không lưu lại.
const SENSITIVE: &str = "x-kde-passwordManagerHint";
/// Để nhận ra nội dung do chính ta đưa ra.
const OURS: &str = "application/x-voice-bridge";
/// Không phải nội dung, chỉ là phần thương lượng của X11.
const NOT_CONTENT: [&str; 5] = ["TARGETS", "MULTIPLE", "TIMESTAMP", "SAVE_TARGETS", OURS];

/// Trình lịch sử clipboard đọc ngay khi clipboard đổi: đo được 0,3 tới 3 ms trên Omarchy. Đợi chúng đọc xong rồi mới gửi phím dán,
/// để lần đọc sau đó chắc là của ứng dụng đích.
const EAGER_READERS: Duration = Duration::from_millis(20);
const ACCEPTED: Duration = Duration::from_millis(500);
/// Chép trước trong lúc trang đang xử lý: có thời gian.
const COPY_AHEAD: Duration = Duration::from_secs(1);
/// Chưa kịp chép trước thì người dùng đang đợi.
const COPY_NOW: Duration = Duration::from_millis(300);
const MOST_BYTES: usize = 64 << 20;

/// Kiểu nội dung và nội dung, theo thứ tự ứng dụng gốc đưa ra.
type Contents = Arc<Vec<(String, Vec<u8>)>>;

#[derive(Clone)]
pub struct Clipboard {
    connection: Connection,
    queue: QueueHandle<Listener>,
    manager: Manager,
    device: Device,
    shared: Arc<Shared>,
}

struct Shared {
    origin: Instant,
    state: Mutex<State>,
    changed: Condvar,
}

#[derive(Default)]
struct State {
    /// Nội dung đang có trên clipboard. Đổi là tăng `serial`.
    current: Option<Offered>,
    serial: u64,
    ours: Option<Held>,
    /// Bản chép trước của nội dung mang số này. `None` ở trong: đang chép.
    ahead: Option<(u64, Option<Contents>)>,
    broken: bool,
}

struct Offered {
    offer: Offer,
    types: Vec<String>,
}

/// Ta đang giữ clipboard.
struct Held {
    source: Source,
    /// Nội dung của người dùng: đang đưa ra, hoặc sẽ đưa lại sau khi dán xong.
    users: Contents,
    /// Đang dán. `None`: đang đưa ra chính `users`.
    paste: Option<PasteWatch>,
}

impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn now(&self) -> Duration {
        self.origin.elapsed()
    }

    /// Đợi tới khi `ready`, tối đa `limit`.
    fn wait_until(&self, limit: Duration, ready: impl Fn(&State) -> bool) -> MutexGuard<'_, State> {
        let waiting = |s: &mut State| !s.broken && !ready(s);
        let waited = self
            .changed
            .wait_timeout_while(self.state(), limit, waiting);
        waited.unwrap_or_else(PoisonError::into_inner).0
    }
}

fn refused(what: impl ToString) -> DesktopError {
    DesktopError::Refused(what.to_string())
}

impl Clipboard {
    pub fn connect() -> Result<Self> {
        let connection = Connection::connect_to_env().map_err(refused)?;
        let (globals, mut events) =
            registry_queue_init::<Listener>(&connection).map_err(refused)?;
        let queue = events.handle();
        let manager: Manager = globals.bind(&queue, 1..=1, ()).map_err(refused)?;
        let seat: WlSeat = globals.bind(&queue, 1..=1, ()).map_err(refused)?;
        let device = manager.get_data_device(&seat, &queue, ());
        let shared = Arc::new(Shared {
            origin: Instant::now(),
            state: Mutex::default(),
            changed: Condvar::new(),
        });
        let mut listener = Listener(Arc::clone(&shared));
        events.roundtrip(&mut listener).map_err(refused)?; // nhận nội dung đang có
        thread::Builder::new()
            .name("clipboard".into())
            .spawn(move || {
                while events.blocking_dispatch(&mut listener).is_ok() {}
                listener.0.state().broken = true;
                listener.0.changed.notify_all();
            })
            .map_err(|e| DesktopError::Command("clipboard", e))?;
        Ok(Self {
            connection,
            queue,
            manager,
            device,
            shared,
        })
    }

    pub fn broken(&self) -> bool {
        self.shared.state().broken
    }

    /// Chép trước nội dung đang có, trên luồng khác.
    pub fn copy_ahead(&self) {
        let mut state = self.shared.state();
        let serial = state.serial;
        let known = matches!(&state.ahead, Some((s, _)) if *s == serial);
        let Some((offer, types)) = state.foreign().filter(|_| !known) else {
            return;
        };
        state.ahead = Some((serial, None));
        drop(state);
        let (connection, shared) = (self.connection.clone(), Arc::clone(&self.shared));
        thread::spawn(move || {
            let contents = read_all(&connection, &offer, types, COPY_AHEAD);
            let mut state = shared.state();
            if let Some((s, slot)) = &mut state.ahead
                && *s == serial
            {
                *slot = Some(contents);
                shared.changed.notify_all();
            }
        });
    }

    /// `press` gửi phím dán. Trả về `true` khi đã có người đọc; nội dung cũ tự quay lại ngay sau đó.
    /// `false`: không ai đọc, chữ vẫn nằm trên clipboard.
    pub fn paste(&self, text: &str, press: impl FnOnce() -> Result<()>) -> Result<bool> {
        let users = self.users_contents();
        let mut contents: Vec<_> = TEXT_TYPES
            .iter()
            .map(|kind| ((*kind).to_owned(), text.as_bytes().to_vec()))
            .collect();
        contents.push((SENSITIVE.to_owned(), b"secret".to_vec()));
        let source = self.offer(contents.into(), &users, Some(PasteWatch::default()));

        let mine = |s: &State| s.ours.as_ref().is_some_and(|h| h.source == source);
        let accepted = |s: &State| !mine(s) || s.current_is_ours();
        let state = self.shared.wait_until(ACCEPTED, accepted);
        if state.broken || !mine(&state) || !state.current_is_ours() {
            return Err(refused("không đặt được clipboard"));
        }
        drop(state);
        thread::sleep(EAGER_READERS);

        if let Some(watch) = self.shared.state().watching(&source) {
            watch.key_sent(self.shared.now());
        }
        press()?;
        self.restore_when_read(source.clone());
        // Không còn theo dõi nữa cũng là xong: đã trả lại, hoặc người dùng vừa chép thứ khác.
        let read = |s: &State| {
            let held = s.ours.as_ref().filter(|h| h.source == source);
            held.and_then(|h| h.paste.as_ref())
                .is_none_or(PasteWatch::was_read)
        };
        Ok(read(&self.shared.wait_until(UNREAD, read)))
    }

    /// Thôi giữ clipboard. Trả về nội dung của người dùng, một định dạng dùng được nhất, để bên gọi nhờ chương trình khác giữ tiếp.
    /// Mật khẩu thì không: nó chỉ nên sống cùng ứng dụng.
    pub fn give_up(&self) -> Option<(String, Vec<u8>)> {
        // Vừa dán xong thì đợi nốt nội dung cũ quay lại.
        let settled = |s: &State| {
            let paste = s.ours.as_ref().and_then(|h| h.paste.as_ref());
            !paste.is_some_and(PasteWatch::was_read)
        };
        let mut state = self.shared.wait_until(MAYBE_A_PROBE, settled);
        let users = state.ours.take()?.users;
        drop(state);
        let find = |wanted: &dyn Fn(&str) -> bool| users.iter().find(|(kind, _)| wanted(kind));
        let best = match find(&|kind| kind == SENSITIVE) {
            Some(_) => None,
            None => find(&|kind| TEXT_TYPES.contains(&kind))
                .or_else(|| find(&|kind| kind.starts_with("image/")))
                .or_else(|| users.first())
                .cloned(),
        };
        if best.is_none() {
            self.device.set_selection(None);
            let _ = self.connection.flush(); // sắp tắt, mất kết nối thì cũng là xong
        }
        best
    }

    /// Nội dung của người dùng, để trả lại sau khi dán.
    fn users_contents(&self) -> Contents {
        self.copy_ahead(); // chưa chép, hoặc người dùng vừa chép thứ khác
        let ready = |s: &State| s.ours.is_some() || !matches!(s.ahead, Some((_, None)));
        let state = self.shared.wait_until(COPY_NOW, ready);
        if let Some(held) = &state.ours {
            return Arc::clone(&held.users);
        }
        match &state.ahead {
            Some((serial, Some(contents))) if *serial == state.serial => Arc::clone(contents),
            _ => Contents::default(),
        }
    }

    /// Đưa `contents` lên clipboard. Trống thì xóa clipboard.
    fn offer(&self, contents: Contents, users: &Contents, paste: Option<PasteWatch>) -> Source {
        let source = self
            .manager
            .create_data_source(&self.queue, Arc::clone(&contents));
        for (kind, _) in contents.iter() {
            source.offer(kind.clone());
        }
        source.offer(OURS.to_owned());
        // Ghi trước khi gửi: lần đọc đầu tiên có thể tới ngay.
        let old = self.shared.state().ours.replace(Held {
            source: source.clone(),
            users: Arc::clone(users),
            paste,
        });
        self.device.set_selection(Some(&source));
        if let Some(old) = old {
            old.source.destroy();
        }
        let _ = self.connection.flush(); // hỏng kết nối thì luồng nghe báo `broken`
        source
    }

    fn restore_when_read(&self, source: Source) {
        let this = self.clone();
        thread::spawn(move || {
            let mut state = this.shared.state();
            loop {
                if state.broken {
                    return;
                }
                let held = state.ours.as_ref().filter(|h| h.source == source);
                let Some((held, watch)) = held.and_then(|h| Some((h, h.paste.as_ref()?))) else {
                    return; // người dùng đã chép thứ khác, hoặc có lần dán mới
                };
                let due = watch.restore_at();
                let left = due.map(|due| due.saturating_sub(this.shared.now()));
                if left.is_some_and(|left| left.is_zero()) {
                    let users = Arc::clone(&held.users);
                    drop(state);
                    this.restore(&source, &users);
                    return;
                }
                let changed = &this.shared.changed;
                state = match left {
                    Some(left) => {
                        let waited = changed.wait_timeout(state, left);
                        waited.unwrap_or_else(PoisonError::into_inner).0
                    }
                    None => changed.wait(state).unwrap_or_else(PoisonError::into_inner),
                };
            }
        });
    }

    fn restore(&self, pasted: &Source, users: &Contents) {
        if !users.is_empty() {
            self.offer(Arc::clone(users), users, None);
            return;
        }
        let mut state = self.shared.state();
        if state.ours.as_ref().is_some_and(|h| h.source == *pasted) {
            state.ours = None;
            self.device.set_selection(None);
            pasted.destroy();
            let _ = self.connection.flush();
        }
    }
}

impl State {
    /// Lần dán đang chờ người đọc của `source`.
    fn watching(&mut self, source: &Source) -> Option<&mut PasteWatch> {
        let held = self.ours.as_mut().filter(|h| h.source == *source)?;
        held.paste.as_mut()
    }

    fn current_is_ours(&self) -> bool {
        let types = self.current.as_ref().map(|o| &o.types);
        types.is_some_and(|t| t.iter().any(|t| t == OURS))
    }

    /// Nội dung do chương trình khác đưa ra.
    fn foreign(&self) -> Option<(Offer, Vec<String>)> {
        if self.current_is_ours() {
            return None;
        }
        let current = self.current.as_ref()?;
        Some((current.offer.clone(), current.types.clone()))
    }
}

/// Đọc mọi định dạng cùng lúc. Định dạng nào không kịp thì bỏ.
fn read_all(
    connection: &Connection,
    offer: &Offer,
    types: Vec<String>,
    limit: Duration,
) -> Contents {
    let end = Instant::now() + limit;
    let mut readers = Vec::new();
    for kind in types {
        if NOT_CONTENT.contains(&kind.as_str()) || readers.iter().any(|(k, _)| *k == kind) {
            continue;
        }
        let Ok((reader, writer)) = pipe_with(PipeFlags::CLOEXEC) else {
            break;
        };
        offer.receive(kind.clone(), writer.as_fd());
        drop(writer); // chỉ còn bên kia giữ đầu ghi, nên họ đóng là ta biết hết
        readers.push((kind, thread::spawn(move || read_to_end(reader, end))));
    }
    if connection.flush().is_err() {
        return Contents::default();
    }
    let read = readers
        .into_iter()
        .filter_map(|(kind, reader)| Some((kind, reader.join().ok()??)));
    Arc::new(read.collect())
}

fn read_to_end(from: OwnedFd, end: Instant) -> Option<Vec<u8>> {
    let mut from = File::from(from);
    let mut bytes = Vec::new();
    let mut chunk = vec![0; 1 << 16];
    loop {
        let left = end.checked_duration_since(Instant::now())?;
        let mut ready = [PollFd::new(&from, PollFlags::IN)];
        let left = Timespec::try_from(left).ok()?;
        if poll(&mut ready, Some(&left)).ok()? == 0 {
            return None;
        }
        match from.read(&mut chunk).ok()? {
            0 => return Some(bytes),
            n if bytes.len() + n > MOST_BYTES => return None,
            n => bytes.extend_from_slice(&chunk[..n]),
        }
    }
}

struct Listener(Arc<Shared>);

delegate_noop!(Listener: ignore Manager);
delegate_noop!(Listener: ignore WlSeat);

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

impl Dispatch<Device, ()> for Listener {
    fn event(
        listener: &mut Self,
        _: &Device,
        event: device::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            device::Event::Selection { id } => {
                let mut state = listener.0.state();
                let new = id.map(|offer| {
                    let types = offer.data::<Types>().map(Types::take).unwrap_or_default();
                    Offered { offer, types }
                });
                if let Some(old) = std::mem::replace(&mut state.current, new) {
                    old.offer.destroy();
                }
                state.serial += 1;
                listener.0.changed.notify_all();
            }
            device::Event::PrimarySelection { id: Some(offer) } => offer.destroy(),
            _ => {}
        }
    }

    event_created_child!(Listener, Device, [
        device::EVT_DATA_OFFER_OPCODE => (Offer, Types::default()),
    ]);
}

/// Các kiểu của một nội dung, tới từng cái một trước khi nội dung đó lên clipboard.
#[derive(Default)]
struct Types(Mutex<Vec<String>>);

impl Types {
    fn list(&self) -> MutexGuard<'_, Vec<String>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn take(&self) -> Vec<String> {
        std::mem::take(&mut self.list())
    }
}

impl Dispatch<Offer, Types> for Listener {
    fn event(
        _: &mut Self,
        _: &Offer,
        event: offer::Event,
        types: &Types,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let offer::Event::Offer { mime_type } = event {
            types.list().push(mime_type);
        }
    }
}

impl Dispatch<Source, Contents> for Listener {
    fn event(
        listener: &mut Self,
        source: &Source,
        event: source::Event,
        contents: &Contents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let shared = &listener.0;
        match event {
            source::Event::Send { mime_type, fd } => {
                let now = shared.now();
                if TEXT_TYPES.contains(&mime_type.as_str())
                    && let Some(watch) = shared.state().watching(source)
                {
                    watch.read(now);
                    shared.changed.notify_all();
                }
                let contents = Arc::clone(contents);
                // Bên kia có thể đọc chậm: đừng để nó giữ luồng nghe.
                thread::spawn(move || {
                    if let Some((_, bytes)) = contents.iter().find(|(kind, _)| *kind == mime_type) {
                        let _ = File::from(fd).write_all(bytes); // bên kia bỏ đi giữa chừng cũng không sao
                    }
                });
            }
            source::Event::Cancelled => {
                let ours = &mut shared.state().ours;
                if ours.take_if(|h| h.source == *source).is_some() {
                    source.destroy();
                    shared.changed.notify_all();
                }
            }
            _ => {}
        }
    }
}
