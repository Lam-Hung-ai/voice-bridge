//! Lượt nói nhìn từ phía người dùng: phím, nút trên khung nổi, màn hình khóa, máy ngủ đều vào **một hàng đợi**, ở đây quyết định lúc
//! nào nghe, dừng, bỏ, và chữ đi đâu.
//!
//! Nằm trong engine chứ không ở giao diện: giao diện treo thì phím và micro vẫn đúng.

use crate::Object;
use crate::config;
use crate::desktop::{KeyWatch, SleepWatch, Tell, UserDesktop, UserEvent, WindowId};
use crate::engine::Engine;
use crate::history::EntryId;
use crate::settings::{Settings, private_replace};
use crate::state::{KeyStatus, Notice, Overlay, TalkKeyState};
use crate::turn::{Fail, Turn};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::io::Write;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::{Mutex, Notify};
use tokio::task::{spawn_blocking, spawn_local};
use tokio::time::{sleep, sleep_until};
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_core::shortcut::Shortcut;
use voice_bridge_core::talk_key::{Action, Input, TalkKey};

/// Bao lâu xem lại một lần, trong lúc thu, màn hình có bị khóa hay máy vừa ngủ không.
const CHECK_SCREEN: Duration = Duration::from_millis(500);
/// Đồng hồ treo tường chạy nhanh hơn đồng hồ máy chừng này là máy vừa ngủ dậy.
const SLEPT: Duration = Duration::from_secs(3);
/// Nhắc "giữ phím để nói" vài lần đầu thôi.
const HINTS: u32 = 3;
/// Chờ trang chat sẵn sàng rồi mới hỏi về câu nói dở: hỏi sớm thì bấm cũng chưa làm được gì.
const CHECK_PAGES: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Nhấn và nhả phím, khi phím được gán ngoài ứng dụng.
    Press,
    Release,
    Cancel,
    Finish,
    /// Chưa nghe thì nghe rảnh tay, đang nghe thì dừng.
    Toggle,
    /// Lấy chữ từ câu vừa hủy hoặc vừa hỏng.
    Again,
}

impl Command {
    pub const ALL: [(&str, Self); 6] = [
        ("press", Self::Press),
        ("release", Self::Release),
        ("cancel", Self::Cancel),
        ("finish", Self::Finish),
        ("toggle", Self::Toggle),
        ("again", Self::Again),
    ];

    pub fn parse(name: &str) -> Option<Self> {
        let known = Self::ALL.iter().find(|(n, _)| *n == name);
        known.map(|(_, command)| *command)
    }

    pub fn name(self) -> &'static str {
        let known = Self::ALL.iter().find(|(_, c)| *c == self);
        known.map_or("", |(name, _)| name)
    }
}

/// Thứ vào hàng đợi, kèm lúc nó thật sự xảy ra.
enum Message {
    User(UserEvent),
    /// Từ nguồn phím thứ mấy, xem `keys_id`.
    Key(u64, UserEvent),
    Command(Command, Instant),
}

enum Kept {
    /// Vừa hủy hoặc vừa hỏng, bản thu còn trong bộ nhớ.
    Turn(Rc<Turn>),
    /// Lần chạy trước bỏ dở, bản thu nằm trong lịch sử.
    Entry(EntryId),
}

/// Chữ ra rồi thì đưa đi đâu.
enum Destination {
    /// Vào cửa sổ này nếu người dùng còn ở đó.
    Window(Option<WindowId>),
    /// Người dùng có thể đã ở chỗ khác hẳn lúc nói câu này, nên không dán.
    Clipboard,
}

pub struct Dictation {
    engine: Rc<Engine>,
    desktop: Arc<dyn UserDesktop>,
    queue: UnboundedSender<Message>,
    /// Mốc của mọi thời điểm trong `key`.
    origin: Instant,
    key: RefCell<TalkKey>,
    /// Lượt đang nghe do phần này điều khiển.
    current: RefCell<Option<Rc<Turn>>>,
    /// Câu lấy lại được bằng [`Command::Again`].
    kept: RefCell<Option<Kept>>,
    /// Lời nhắn đang hiện thì tự hết lúc nào.
    message_until: Cell<Option<Instant>>,
    /// Tăng mỗi lần đổi lời nhắn.
    message_id: Cell<u64>,
    hints_left: Cell<u32>,
    /// Số lượt chưa xong.
    unfinished: Cell<usize>,
    talk_key: RefCell<Option<Shortcut>>,
    keys: RefCell<Option<Box<dyn KeyWatch>>>,
    /// Tăng mỗi lần đổi phím nói, để bỏ qua tin tới muộn từ phím cũ.
    keys_id: Cell<u64>,
    /// Đổi phím lần lượt: nghe phím mới khi phím cũ chưa trả xong thì có thể tự thấy phím đó "đã có chủ".
    switching: Mutex<()>,
    sleep: RefCell<Option<SleepWatch>>,
    /// Hai câu xong gần nhau thì dán lần lượt.
    pasting: Mutex<()>,
    wake: Notify,
}

impl Dictation {
    /// Chạy tới khi mọi tác vụ của engine bị bỏ.
    pub fn start(engine: &Rc<Engine>, desktop: Arc<dyn UserDesktop>) -> Rc<Self> {
        let (queue, inbox) = unbounded_channel();
        let shown = std::fs::read_to_string(engine.config.hints_file()); // chưa có tệp là chưa nhắc lần nào
        let hints_shown = shown.map_or(0, |shown| shown.trim().parse().unwrap_or(0));
        let this = Rc::new(Self {
            engine: Rc::clone(engine),
            desktop,
            queue,
            origin: Instant::now(),
            key: RefCell::default(),
            current: RefCell::default(),
            kept: RefCell::default(),
            message_until: Cell::new(None),
            message_id: Cell::new(0),
            hints_left: Cell::new(HINTS.saturating_sub(hints_shown)),
            unfinished: Cell::new(0),
            talk_key: RefCell::new(engine.config.talk_key.clone()),
            keys: RefCell::default(),
            keys_id: Cell::new(0),
            switching: Mutex::new(()),
            sleep: RefCell::default(),
            pasting: Mutex::new(()),
            wake: Notify::new(),
        });
        spawn_local(Rc::clone(&this).run(inbox));
        if this.talk_key.borrow().is_some() {
            this.watch_for_sleep();
        }
        spawn_local(Rc::clone(&this).listen_to_the_keyboard());
        spawn_local(Rc::clone(&this).offer_recovery());
        this
    }

    /// Trả về ngay; kết quả hiện ở [`Overlay`].
    pub fn command(&self, command: Command) {
        self.send(Message::Command(command, Instant::now()));
    }

    fn send(&self, message: Message) {
        let _ = self.queue.send(message); // hàng đợi sống lâu bằng `self`
    }

    /// Dùng cài đặt mới ngay, không phải chạy lại engine.
    pub fn apply(self: &Rc<Self>, settings: &Settings) {
        self.engine.history.set_keep(settings.keep_history);
        let microphone = settings.microphone.as_ref();
        self.engine.use_microphone(microphone.map(|m| m.id.clone()));
        let talk = config::talk_key(settings);
        if *self.talk_key.borrow() == talk {
            return;
        }
        self.interrupted(); // đang giữ phím cũ thì lần nhả sẽ không bao giờ tới
        self.key.take(); // và lần nhấn phím mới không phải là phím cũ lặp lại
        self.talk_key.replace(talk);
        spawn_local(Rc::clone(self).listen_to_the_keyboard());
    }

    fn watch_for_sleep(&self) {
        if self.sleep.borrow().is_some() {
            return;
        }
        let queue = self.queue.clone();
        let tell: Tell = Arc::new(move |event| {
            let _ = queue.send(Message::User(event)); // engine đã tắt thì không còn ai cần nghe
        });
        self.sleep.replace(Some(SleepWatch::start(&tell)));
    }

    /// Trả phím cũ lại cho hệ thống rồi mới nghe phím mới.
    async fn listen_to_the_keyboard(self: Rc<Self>) {
        let id = self.keys_id.get() + 1;
        self.keys_id.set(id);
        let _in_turn = self.switching.lock().await;
        if self.keys_id.get() != id {
            return; // vừa đổi thêm lần nữa
        }
        let old = self.keys.take();
        let talk = self.talk_key.borrow().clone();
        let Some(talk) = talk else {
            self.engine.show(|shown| shown.talk_key = None);
            return drop(spawn_blocking(|| drop(old)).await);
        };
        self.show_key(KeyStatus::Starting);
        let queue = self.queue.clone();
        let tell: Tell = Arc::new(move |event| {
            let _ = queue.send(Message::Key(id, event));
        });
        let desktop = Arc::clone(&self.desktop);
        let watch = move || {
            drop(old);
            desktop.watch_keys(&talk, &tell)
        };
        match spawn_blocking(watch).await {
            Ok(Ok(keys)) => drop(self.keys.replace(Some(keys))),
            Ok(Err(e)) => {
                log::warn!("không nghe được phím nói: {e}");
                self.show_key(KeyStatus::Unsupported);
            }
            Err(e) => log::error!("luồng nghe phím hỏng: {e}"),
        }
    }

    async fn run(self: Rc<Self>, mut inbox: UnboundedReceiver<Message>) {
        loop {
            let deadline = self.key.borrow().deadline();
            let key_due = deadline.map(|d| self.origin + d);
            tokio::select! {
                message = inbox.recv() => match message {
                    Some(message) => self.receive(message),
                    None => return,
                },
                () = until(key_due) => self.key_is_due(),
                () = until(self.message_until.get()) => self.say(Overlay::Hidden, None),
                () = self.wake.notified() => {}
            }
        }
    }

    fn receive(self: &Rc<Self>, message: Message) {
        match message {
            Message::Key(id, event) if id == self.keys_id.get() => {
                self.receive(Message::User(event));
            }
            Message::Key(..) => {}
            Message::User(UserEvent::Press { at }) => self.input(Input::Press, at),
            Message::User(UserEvent::Release { at }) => self.input(Input::Release, at),
            Message::User(UserEvent::Cancel { at }) => self.input(Input::Cancel, at),
            Message::User(UserEvent::Interrupted) => self.interrupted(),
            Message::User(UserEvent::KeyStatus(status)) => self.show_key(status),
            Message::Command(Command::Again, _) => self.again(),
            Message::Command(Command::Cancel, _) if self.asking_about_interrupted() => {
                self.say(Overlay::Hidden, None);
            }
            Message::Command(command, at) => {
                self.adopt();
                self.input(
                    match command {
                        Command::Press => Input::Press,
                        Command::Release => Input::Release,
                        Command::Cancel => Input::Cancel,
                        Command::Toggle => Input::Toggle,
                        Command::Finish | Command::Again => Input::Finish,
                    },
                    at,
                );
            }
        }
    }

    // ---------- phím ----------

    fn time(&self, at: Instant) -> Duration {
        at.saturating_duration_since(self.origin)
    }

    fn input(self: &Rc<Self>, input: Input, at: Instant) {
        let actions = self.key.borrow_mut().on(input, self.time(at));
        for action in actions {
            self.act(action);
        }
        self.show_hands_free();
    }

    fn key_is_due(self: &Rc<Self>) {
        let action = self.key.borrow_mut().tick(self.time(Instant::now()));
        if let Some(action) = action {
            self.act(action);
        }
        self.show_hands_free();
    }

    fn act(self: &Rc<Self>, action: Action) {
        if action == Action::Start {
            return self.begin();
        }
        let Some(t) = self.current.take() else {
            return;
        };
        self.engine.release(&t);
        self.hold_cancel_key(false);
        match action {
            Action::Stop { at } => t.end_at(self.origin + at),
            Action::Cancel => {
                t.cancel();
                self.kept.replace(Some(Kept::Turn(t)));
                self.say(Overlay::Cancelled, Some(5));
            }
            Action::Discard | Action::Start => {
                t.cancel();
                self.hint_to_hold_the_key();
            }
        }
    }

    /// Người mới hay chạm rồi nhả. Nhắc vài lần rồi thôi hẳn, kể cả khi mở lại ứng dụng.
    fn hint_to_hold_the_key(self: &Rc<Self>) {
        let Some(left) = self.hints_left.get().checked_sub(1) else {
            return;
        };
        self.hints_left.set(left);
        let notice = Notice::HoldToTalk;
        self.say(Overlay::Notice { notice }, Some(3));
        let file = self.engine.config.hints_file();
        if let Err(e) = private_replace(&file, |file| write!(file, "{}", HINTS - left)) {
            log::warn!("không nhớ được là đã nhắc: {e}"); // cùng lắm là lần sau nhắc lại
        }
    }

    fn begin(self: &Rc<Self>) {
        self.say(Overlay::Hidden, None);
        self.kept.take();
        match self.engine.listen() {
            Ok(t) => self.take_over(t),
            Err(e) => {
                log::warn!("chưa nghe được: {e}");
                let _ = self
                    .key
                    .borrow_mut()
                    .on(Input::TurnEnded, self.time(Instant::now()));
                self.say_failed(e.code, false);
            }
        }
    }

    fn take_over(self: &Rc<Self>, t: Rc<Turn>) {
        self.current.replace(Some(Rc::clone(&t)));
        self.hold_cancel_key(true);
        spawn_local(Rc::clone(self).watch_the_screen(Rc::clone(&t)));
        spawn_local(Rc::clone(self).see_through(t));
    }

    /// Micro đang mở do lệnh `start` (dòng lệnh, `vbctl` bản cũ): nút ✕, ✓ và các lệnh khác vẫn phải có tác dụng với nó.
    fn adopt(self: &Rc<Self>) {
        if self.current.borrow().is_some() || self.key.borrow().recording() {
            return;
        }
        if let Some(t) = self
            .engine
            .listening()
            .filter(|t| t.stopped_at.get().is_none())
        {
            let _ = self
                .key
                .borrow_mut()
                .on(Input::Toggle, self.time(Instant::now()));
            self.take_over(t);
        }
    }

    fn interrupted(self: &Rc<Self>) {
        self.adopt();
        self.input(Input::Interrupted, Instant::now());
    }

    /// Khóa màn hình, hoặc máy ngủ, là người dùng không còn thấy micro đang mở.
    async fn watch_the_screen(self: Rc<Self>, t: Rc<Turn>) {
        let began = (Instant::now(), SystemTime::now());
        while t.stopped_at.get().is_none() {
            let locked = self.screen_is_locked().await;
            let slept = began
                .1
                .elapsed()
                .is_ok_and(|real| real.saturating_sub(began.0.elapsed()) > SLEPT);
            if (slept || locked) && t.stopped_at.get().is_none() {
                log::info!("màn hình khóa hoặc máy vừa ngủ: ngừng nghe");
                return self.interrupted();
            }
            tokio::select! {
                () = sleep(CHECK_SCREEN) => {}
                () = t.wait_stopped() => {}
            }
        }
    }

    async fn screen_is_locked(&self) -> bool {
        let desktop = Arc::clone(&self.desktop);
        let locked = spawn_blocking(move || desktop.locked()).await;
        locked.unwrap_or(false)
    }

    // ---------- chữ ----------

    /// Theo một lượt từ lúc nghe tới lúc chữ vào chỗ.
    async fn see_through(self: Rc<Self>, t: Rc<Turn>) {
        self.count_unfinished(1);
        t.wait_stopped().await;
        self.ended_by_itself(&t);
        let target = if t.cancelled.get() {
            None
        } else {
            let desktop = Arc::clone(&self.desktop);
            let look = move || {
                desktop.prepare_paste();
                desktop.active_window()
            };
            spawn_blocking(look).await.ok().flatten()
        };
        self.finish(&t, Destination::Window(target)).await;
    }

    async fn finish(self: &Rc<Self>, t: &Rc<Turn>, to: Destination) {
        let result = t.result().await;
        self.deliver(t, &result, to).await;
        self.count_unfinished(-1);
        // Có chuyện quan trọng hơn đang hiện thì thôi: cửa sổ chính vẫn ghi rõ là lịch sử đang hỏng.
        if !t.wait_saved().await && self.shown_message() == Overlay::Hidden {
            self.notice(Notice::NotSaved);
        }
    }

    /// Hết giờ, hoặc micro hỏng: không ai nhả phím cả, nên phải tự trả chỗ.
    fn ended_by_itself(self: &Rc<Self>, t: &Rc<Turn>) {
        self.engine.release(t);
        let mine = |c: &mut Rc<Turn>| Rc::ptr_eq(c, t);
        if self.current.borrow_mut().take_if(mine).is_some() {
            self.hold_cancel_key(false);
            self.input(Input::TurnEnded, Instant::now());
            self.wake.notify_one();
        }
    }

    async fn deliver(self: &Rc<Self>, t: &Rc<Turn>, result: &Object, to: Destination) {
        if result.get("type").is_some_and(|kind| kind == "error") {
            let code = result.get("code").and_then(Value::as_str);
            let code = code
                .and_then(ErrorCode::parse)
                .unwrap_or(ErrorCode::Internal);
            // Im lặng, hoặc chính người dùng hủy: không có gì để báo.
            if !matches!(code, ErrorCode::Cancelled | ErrorCode::NoSpeech) {
                let can_retry = t.recording.borrow().has_speech();
                self.kept
                    .replace(can_retry.then(|| Kept::Turn(Rc::clone(t))));
                self.say_failed(code, can_retry);
            }
            return;
        }
        let text = result
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let typed = format!("{text}{}", config::suffix());
        let _in_turn = self.pasting.lock().await;
        let desktop = Arc::clone(&self.desktop);
        let put = move || match to {
            Destination::Window(target) => insert(&*desktop, &typed, target.as_ref()),
            Destination::Clipboard => {
                desktop.copy(&typed)?;
                Ok(Delivery::CopiedOnly)
            }
        };
        let done = spawn_blocking(put).await;
        match done {
            Ok(Ok(Delivery::Pasted))
                if result.get("maybeIncomplete") == Some(&Value::Bool(true)) =>
            {
                self.notice(Notice::MaybeIncomplete);
            }
            Ok(Ok(Delivery::Pasted)) => {}
            Ok(Ok(Delivery::CopiedOnly)) => {
                spawn_local(Rc::clone(self).say_copied());
            }
            Ok(Err(e)) => {
                log::warn!("không đưa được chữ ra ngoài: {e}");
                self.kept.replace(Some(Kept::Turn(Rc::clone(t))));
                self.say_failed(e.code, true);
            }
            Err(e) => {
                log::error!("luồng dán chữ hỏng: {e}");
                self.kept.replace(Some(Kept::Turn(Rc::clone(t))));
                self.say_failed(ErrorCode::Internal, true);
            }
        }
    }

    fn again(self: &Rc<Self>) {
        match self.kept.take() {
            Some(Kept::Turn(old)) => match self.engine.again(&old, None) {
                Ok(t) => {
                    self.say(Overlay::Hidden, None);
                    spawn_local(Rc::clone(self).see_through(t));
                }
                Err(e) => {
                    self.kept.replace(Some(Kept::Turn(old)));
                    self.say_failed(e.code, true);
                }
            },
            Some(Kept::Entry(id)) => {
                self.say(Overlay::Hidden, None);
                spawn_local(Rc::clone(self).recover(id));
            }
            None => {}
        }
    }

    // ---------- câu nói dở từ lần chạy trước ----------

    async fn offer_recovery(self: Rc<Self>) {
        let id = self.engine.history.interrupted().await;
        // Người dùng đang bận nói câu khác thì đợi: câu cũ nằm trong lịch sử, không mất đi đâu.
        while !self.engine.can_dictate()
            || self.unfinished.get() > 0
            || self.shown_message() != Overlay::Hidden
        {
            sleep(CHECK_PAGES).await;
        }
        self.kept.replace(Some(Kept::Entry(id)));
        self.say(Overlay::Interrupted, Some(20));
    }

    fn asking_about_interrupted(&self) -> bool {
        self.shown_message() == Overlay::Interrupted
    }

    async fn recover(self: Rc<Self>, id: EntryId) {
        match self.engine.retry_entry(id, None).await {
            Ok(t) => {
                self.count_unfinished(1);
                self.finish(&t, Destination::Clipboard).await;
            }
            Err(e) => {
                let can_retry = e.code != ErrorCode::RecordingGone;
                self.kept.replace(can_retry.then_some(Kept::Entry(id)));
                self.say_failed(e.code, can_retry);
            }
        }
    }

    // ---------- báo ra ngoài ----------

    fn count_unfinished(&self, change: isize) {
        let count = self.unfinished.get().saturating_add_signed(change);
        self.unfinished.set(count);
        if let Some(sleep) = &*self.sleep.borrow() {
            sleep.busy(count > 0);
        }
    }

    fn hold_cancel_key(&self, hold: bool) {
        if let Some(keys) = &*self.keys.borrow() {
            keys.hold_cancel_key(hold);
        }
    }

    fn show_key(&self, status: KeyStatus) {
        let shortcut = self.talk_key.borrow();
        let talk_key = shortcut.as_ref().map(|s| TalkKeyState {
            shortcut: s.to_string(),
            status,
        });
        self.engine.show(|shown| shown.talk_key = talk_key);
    }

    fn show_hands_free(&self) {
        let hands_free = self.key.borrow().hands_free();
        self.engine.show(|shown| shown.hands_free = hands_free);
    }

    /// Đang khóa màn hình thì không ai thấy lời nhắn: giữ nó tới khi mở khóa.
    async fn say_copied(self: Rc<Self>) {
        let notice = Notice::Copied;
        self.say(Overlay::Notice { notice }, None);
        let mine = self.message_id.get();
        while self.message_id.get() == mine && self.screen_is_locked().await {
            sleep(CHECK_SCREEN).await;
        }
        if self.message_id.get() == mine {
            self.notice(notice);
        }
    }

    fn notice(&self, notice: Notice) {
        self.say(Overlay::Notice { notice }, Some(5));
    }

    fn shown_message(&self) -> Overlay {
        let mut message = Overlay::Hidden;
        self.engine.show(|shown| message.clone_from(&shown.message));
        message
    }

    fn say_failed(&self, code: ErrorCode, can_retry: bool) {
        let code = code.as_str().to_owned();
        self.say(Overlay::Failed { code, can_retry }, Some(8));
    }

    fn say(&self, message: Overlay, seconds: Option<u64>) {
        let until = seconds.map(|s| Instant::now() + Duration::from_secs(s));
        self.message_until.set(until);
        self.message_id.set(self.message_id.get() + 1);
        self.engine.show(|shown| shown.message = message);
        self.wake.notify_one(); // vòng lặp phải tính lại lúc hết giờ
    }
}

async fn until(at: Option<Instant>) {
    match at {
        Some(at) => sleep_until(at.into()).await,
        None => std::future::pending().await,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Pasted,
    /// Không dán bừa; chữ nằm ở clipboard.
    CopiedOnly,
}

/// Dán `text` nếu người dùng còn ở cửa sổ `target`. Không dán được thì để chữ ở clipboard: thà vậy còn hơn mất câu.
pub fn insert(
    desktop: &dyn UserDesktop,
    text: &str,
    target: Option<&WindowId>,
) -> Result<Delivery, Fail> {
    if !desktop.locked() && desktop.active_window().as_ref() == target {
        match desktop.paste(text) {
            Ok(true) => return Ok(Delivery::Pasted),
            Ok(false) => log::info!("không có ô nào nhận chữ, để chữ ở clipboard"),
            Err(e) => log::warn!("không dán được, để chữ ở clipboard: {e}"),
        }
    }
    desktop.copy(text)?;
    Ok(Delivery::CopiedOnly)
}

#[cfg(test)]
mod tests;
