//! Bộ điều phối: giữ trạng thái chung và nhận lệnh. Chọn trang ở `pages`, thu tiếng ở `capture`, điều khiển trang ở `drive`,
//! báo trạng thái ở `report`.
//!
//! Chạy trên một luồng. Không giữ `borrow` của `state` qua `.await` (clippy chặn).

mod capture;
mod drive;
mod memory;
mod pages;
mod report;
mod sources;

pub use sources::CHECK_STALE;

use crate::Object;
use crate::chat_pages::{ChatPages, Page};
use crate::config::Config;
use crate::desktop::ChatWindows;
use crate::history::{EntryId, History};
use crate::state::{EngineState, FinishedTurn, Overlay, TalkKeyState};
use crate::turn::{Attempt, Entry, Fail, Mode, Turn, object};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::{Mutex, Notify, watch};
use tokio::task::spawn_local;
use tokio::time::{sleep, timeout};
use voice_bridge_core::audio::Recording;
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_core::pacer::Pacer;
use voice_bridge_core::sources::host_of;

/// Lệnh dừng tới trước lệnh bắt đầu trong khoảng này là một cú chạm quá nhanh, không phải muốn nói.
const STRAY_STOP: Duration = Duration::from_millis(150);

#[derive(Default)]
struct State {
    conns: HashMap<u64, UnboundedSender<String>>,
    /// Trang -> kết nối đang giữ tab đó. Mỗi profile Chrome có extension là một kết nối.
    owner: HashMap<String, u64>,
    /// Trang -> mã ghép cặp của cửa sổ ta đã mở, xem `chat_pages`.
    tokens: HashMap<String, String>,
    /// Theo thứ tự trang nối tới.
    tabs: Vec<(String, Object)>,
    attempt: Option<Rc<Attempt>>,
    recording: Option<Rc<Turn>>,
    last_turn: Option<Rc<Turn>>,
    last: Option<Object>,
    /// Các lượt chưa có kết quả, cũ trước.
    unfinished: Vec<Rc<Turn>>,
    finished: Option<FinishedTurn>,
    lost: Option<Instant>,
    extension: Option<String>,
    /// Giao thức của extension đang nối; `None` là chưa có cái nào.
    protocol: Option<u64>,
    /// Extension cài từ Store mà người dùng chưa bấm đồng ý.
    no_consent: bool,
    reloads: u32,
    waiting: u32,
    failed: HashMap<String, Instant>,
    /// Trang -> lúc nó tải xong lần gần nhất.
    loaded: HashMap<String, Instant>,
    /// Lúc bắt đầu lượt gần nhất.
    last_used: Option<Instant>,
    /// Trang đã xong ít nhất một lượt kể từ lúc mở.
    settled: HashSet<String>,
    reloading: HashMap<String, Instant>,
    poked: HashMap<(String, String), Instant>,
    stray_stop: Option<Instant>,
    seq: u64,
    shown: Shown,
    /// Người dùng đã qua màn hình đầu, xem `Config::asks_first`.
    set_up: bool,
    /// ID của micro người dùng chọn; `None` là micro mặc định.
    microphone: Option<String>,
    /// Nguồn người dùng chọn, cái đầu là nguồn chính.
    chosen: Vec<Page>,
    /// Trang người dùng đã thôi dùng từ lúc engine chạy: không cấp micro cho chúng nữa, tới khi được chọn lại.
    dropped: HashSet<String>,
    /// Trang -> lúc ta mở cửa sổ của nó.
    opening: HashMap<String, Instant>,
    /// Lần mở gần nhất không được thì vì sao.
    not_opened: Option<Fail>,
    /// Có lượt đang đợi trang này mở.
    waiting_for: Option<String>,
}

/// Phần chỉ `dictation` mới biết, để giao diện hiện ra.
#[derive(Default)]
pub struct Shown {
    pub talk_key: Option<TalkKeyState>,
    pub hands_free: bool,
    /// Lời nhắn đang hiện. Có lượt đang thu thì lượt đó được hiện trước.
    pub message: Overlay,
}

pub struct Engine {
    pub config: Config,
    pub history: History,
    pages: ChatPages,
    /// Mở, đóng, hiện từng cửa sổ chat một.
    windows_in_use: Mutex<()>,
    state: RefCell<State>,
    /// Một lượt điều khiển trang tại một thời điểm; lượt sau vẫn đang được thu.
    page: Mutex<()>,
    tabs_changed: Notify,
    /// Có gì đó giao diện cần biết đã đổi, xem `report`.
    changed: Rc<Notify>,
    feed: watch::Sender<EngineState>,
}

fn within(t: Option<&Instant>, d: Duration) -> bool {
    t.is_some_and(|t| t.elapsed() < d)
}

fn text<'a>(m: &'a Object, key: &str) -> &'a str {
    m.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn flag(m: &Object, key: &str) -> bool {
    m.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn number(m: &Object, key: &str) -> f64 {
    m.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn millis(d: Duration) -> Value {
    json!(d.as_millis() as u64)
}

impl Engine {
    pub fn new(config: Config, windows: Arc<dyn ChatWindows>) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        Self {
            history: History::start(config.history_dir(), config.keep_history),
            pages: ChatPages::new(windows, &config),
            windows_in_use: Mutex::new(()),
            state: RefCell::new(State {
                seq: seed, // số lượt không trùng với lần chạy trước mà trang còn nhớ
                chosen: config.pages.clone(),
                dropped: HashSet::new(),
                set_up: config.set_up,
                microphone: config.microphone.clone(),
                ..State::default()
            }),
            config,
            page: Mutex::new(()),
            tabs_changed: Notify::new(),
            changed: Rc::default(),
            feed: watch::Sender::default(),
        }
    }

    /// Dùng từ lượt sau; lượt đang nói thì giữ nguyên micro.
    pub fn use_microphone(&self, id: Option<String>) {
        self.state.borrow_mut().microphone = id;
    }

    pub fn show(&self, change: impl FnOnce(&mut Shown)) {
        change(&mut self.state.borrow_mut().shown);
        self.changed.notify_one();
    }

    /// Bắt đầu nghe micro, không đợi micro mở xong: micro hỏng thì lượt tự kết thúc với lỗi.
    pub fn listen(self: &Rc<Self>) -> Result<Rc<Turn>, Fail> {
        self.must_be_free()?;
        self.some_page_must_work()?;
        Ok(self.begin(self.plan_or_open(None)?, None, Mode::Dictate))
    }

    /// Lượt đang nghe micro, dù ai bắt đầu nó.
    pub fn listening(&self) -> Option<Rc<Turn>> {
        let state = self.state.borrow();
        state.recording.clone().filter(|t| t.file.is_none())
    }

    /// Trả chỗ cho lượt sau. Lượt này vẫn chạy tiếp tới khi có chữ.
    pub fn release(&self, t: &Rc<Turn>) {
        self.state.borrow_mut().release(t);
    }

    fn begin(
        self: &Rc<Self>,
        plan: Option<Vec<String>>,
        file: Option<PathBuf>,
        mode: Mode,
    ) -> Rc<Turn> {
        let spoken = file.is_none() && mode == Mode::Dictate;
        let entry = |id| {
            spoken.then(|| Entry {
                id,
                spoken_at: SystemTime::now(),
            })
        };
        let t = self.new_turn(plan, file, mode, Rc::default(), entry);
        if let Some(entry) = t.entry {
            self.history.begin(entry.id, entry.spoken_at);
        }
        // Ghi nhận lượt ngay, trước mọi bước chờ: lệnh dừng tới sát sau vẫn thấy lượt để dừng.
        self.state.borrow_mut().recording = Some(Rc::clone(&t));
        spawn_local(Rc::clone(self).capture(Rc::clone(&t)));
        let (this, driven) = (Rc::clone(self), Rc::clone(&t));
        spawn_local(async move {
            Rc::clone(&this).drive(driven).await;
            this.open_missing().await; // nguồn dự phòng bị đóng thì mở lại lúc này, khi trang không bận nghe
        });
        t
    }

    fn new_turn(
        &self,
        plan: Option<Vec<String>>,
        file: Option<PathBuf>,
        mode: Mode,
        recording: Rc<RefCell<Recording>>,
        entry: impl FnOnce(EntryId) -> Option<Entry>,
    ) -> Rc<Turn> {
        let mut s = self.state.borrow_mut();
        s.seq += 1;
        let (id, changed) = (s.seq, Rc::clone(&self.changed));
        let t = Turn::new(id, entry(id), changed, plan, file, mode, recording);
        let t = Rc::new(t);
        s.last_turn = Some(Rc::clone(&t));
        s.last_used = Some(Instant::now());
        s.unfinished.push(Rc::clone(&t));
        self.changed.notify_one();
        t
    }

    pub async fn command(self: &Rc<Self>, c: Object) -> Result<Object, Fail> {
        let site = c.get("site").and_then(Value::as_str);
        let file = c.get("file").and_then(Value::as_str).map(PathBuf::from);
        match text(&c, "op") {
            "status" => Ok(self.status()),
            "last" => {
                let last = self.state.borrow().last.clone();
                last.ok_or_else(|| Fail::new(ErrorCode::NothingToRetry, "chưa có lượt nào"))
            }
            "start" => self.start(site).await,
            op @ ("file" | "learn" | "trace") => {
                self.must_be_free()?;
                let mode = match op {
                    "learn" => Mode::Learn,
                    "trace" => Mode::Trace,
                    _ => Mode::Dictate,
                };
                let plan = match mode {
                    Mode::Dictate => self.plan_or_open(site)?,
                    Mode::Learn | Mode::Trace => Some(vec![self.first_host(site)?]),
                };
                Ok(self.begin(plan, file, mode).result().await)
            }
            op @ ("stop" | "cancel") => {
                let current = self.state.borrow().recording.clone();
                // Nhả phím không được cắt ngang một lượt đọc từ file.
                let Some(t) = current.filter(|t| op == "cancel" || t.file.is_none()) else {
                    self.state.borrow_mut().stray_stop = Some(Instant::now());
                    return Err(Fail::new(ErrorCode::NotRecording, "chưa bắt đầu"));
                };
                self.state.borrow_mut().recording = None;
                if op == "cancel" {
                    t.cancel()
                } else {
                    t.end()
                }
                Ok(t.result().await)
            }
            "retry" => {
                let old = self.state.borrow().last_turn.clone();
                let old = old
                    .filter(|o| o.recording.borrow().closed())
                    .ok_or_else(|| {
                        Fail::new(ErrorCode::NothingToRetry, "chưa có lượt nào để phát lại")
                    })?;
                Ok(self.again(&old, site)?.result().await)
            }
            "history" => {
                let page = self.history.page(c.get("before").and_then(Value::as_u64));
                let mut reply = object(json!(page.await?));
                reply.insert("type".into(), json!("history"));
                Ok(reply)
            }
            "retryEntry" => {
                let id = c.get("entry").and_then(Value::as_u64);
                let id = id.ok_or_else(|| Fail::new(ErrorCode::BadCommand, "thiếu mã của câu"))?;
                Ok(self.retry_entry(id, site).await?.result().await)
            }
            op @ ("inspect" | "forget") => self.ask_page(op, site).await,
            "showSource" => {
                let site =
                    site.ok_or_else(|| Fail::new(ErrorCode::BadCommand, "thiếu tên trang"))?;
                self.show_source(host_of(site)).await?;
                Ok(object(json!({"type": "ok"})))
            }
            "unblockMicrophone" => {
                let site =
                    site.ok_or_else(|| Fail::new(ErrorCode::BadCommand, "thiếu tên trang"))?;
                self.unblock_microphone(host_of(site)).await?;
                Ok(object(json!({"type": "ok"})))
            }
            "key" => {
                let host = self.first_host(site)?;
                self.send(&host, json!({"type": "focus", "id": 0}));
                sleep(Duration::from_millis(100)).await;
                self.press_key(&host, text(&c, "file")).await;
                Ok(object(json!({"type": "ok"})))
            }
            op => Err(Fail::new(ErrorCode::BadCommand, format!("lệnh lạ: {op}"))),
        }
    }

    fn status(&self) -> Object {
        let s = self.state.borrow();
        let tabs: Object = s
            .tabs
            .iter()
            .map(|(h, t)| (h.clone(), Value::Object(t.clone())))
            .collect();
        object(
            json!({"type": "status", "extensionConnected": !s.conns.is_empty(), "extensionVersion": s.extension, "tab": tabs,
            "recording": s.recording.is_some(), "processing": s.attempt.is_some()}),
        )
    }

    fn must_be_free(&self) -> Result<(), Fail> {
        if self.config.asks_first && !self.state.borrow().set_up {
            let why = "chưa chọn nguồn ở màn hình đầu của ứng dụng";
            return Err(Fail::new(ErrorCode::NotSetUp, why));
        }
        // Lượt đọc từ tệp đã có kết quả thì phần đọc tệp sẽ tự dừng ngay sau đó, không phải đợi.
        let done = |t: &Rc<Turn>| t.file.is_some() && t.finished();
        match &self.state.borrow().recording {
            Some(t) if !done(t) => Err(Fail::new(
                ErrorCode::AlreadyRecording,
                "đang thu một lượt khác",
            )),
            _ => Ok(()),
        }
    }

    async fn start(self: &Rc<Self>, site: Option<&str>) -> Result<Object, Fail> {
        self.must_be_free()?;
        if within(
            self.state.borrow_mut().stray_stop.take().as_ref(),
            STRAY_STOP,
        ) {
            return Err(Fail::new(
                ErrorCode::TappedTooFast,
                "chạm quá nhanh, hãy giữ phím trong lúc nói",
            ));
        }
        let t = self.begin(self.plan_or_open(site)?, None, Mode::Dictate);
        t.wait_ready().await;
        if t.recording.borrow().closed() || t.cancelled.get() {
            // Micro không mở được: lượt đã kết thúc với lỗi, trả chỗ cho lượt sau.
            if self.state.borrow_mut().release(&t) {
                return Ok(t.result().await);
            }
        }
        log::info!("đang nghe");
        Ok(object(json!({"type": "ok"})))
    }

    async fn ask_page(self: &Rc<Self>, op: &str, site: Option<&str>) -> Result<Object, Fail> {
        if self.state.borrow().attempt.is_some() {
            return Err(Fail::new(ErrorCode::Busy, "đang bận"));
        }
        let host = self.first_host(site)?;
        let a = self.new_attempt(&host, Rc::default(), Pacer::new(0, 0));
        self.send(&host, json!({"type": op, "id": a.id}));
        let _ = timeout(Duration::from_secs(5), async {
            while a.reply.borrow().is_none() {
                a.wake.notified().await;
            }
        })
        .await;
        self.state.borrow_mut().attempt = None;
        a.reply
            .take()
            .ok_or_else(|| Fail::new(ErrorCode::PageNotResponding, "trang không trả lời"))
    }
}

impl State {
    /// Lượt này không còn giữ chỗ thu nữa. `false` nếu chỗ đó đã trống hoặc thuộc về lượt khác.
    fn release(&mut self, t: &Rc<Turn>) -> bool {
        self.recording.take_if(|r| Rc::ptr_eq(r, t)).is_some()
    }

    fn set_tab(&mut self, host: &str, tab: Object) {
        match self.tabs.iter_mut().find(|(h, _)| h == host) {
            Some((_, t)) => *t = tab,
            None => {
                self.loaded.insert(host.to_owned(), Instant::now());
                self.tabs.push((host.to_owned(), tab));
            }
        }
    }

    fn drop_tab(&mut self, host: &str) {
        self.owner.remove(host);
        self.settled.remove(host);
        self.loaded.remove(host);
        self.opening.remove(host);
        self.tabs.retain(|(h, _)| h != host);
    }
}

fn cancelled() -> Fail {
    Fail::new(ErrorCode::Cancelled, "đã hủy")
}

fn nothing_said() -> Fail {
    Fail::new(ErrorCode::NoSpeech, "không có tiếng nói nào trong lượt này")
}

/// Mở tệp để ghi nối, chỉ chủ tài khoản đọc được.
fn private_append(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut options = std::fs::OpenOptions::new();
    options.append(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}

#[cfg(test)]
mod tests {
    use super::pages::PROTOCOL;
    use super::*;
    use crate::desktop::{ChatWindow, Result as Done, WindowId};
    use std::sync::Mutex as SyncMutex;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tokio::sync::mpsc::unbounded_channel;
    use tokio::task::LocalSet;

    /// Nhấn phím chỉ xong khi bài thử cho phép; các việc khác không dùng tới.
    #[derive(Default)]
    struct SlowKeys {
        pressed: SyncMutex<Vec<String>>,
        allowed: AtomicBool,
    }

    impl ChatWindows for SlowKeys {
        fn press_key(&self, window: &WindowId, key: &str) -> Done<()> {
            while !self.allowed.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(1));
            }
            self.pressed.lock().unwrap().push(format!("{window} {key}"));
            Ok(())
        }
        fn open_chat(&self, _: &ChatWindow<'_>) -> Done<WindowId> {
            unreachable!()
        }
        fn hide_chat(&self, _: &WindowId, _: bool) -> Done<()> {
            unreachable!()
        }
        fn show_chat(&self, _: &WindowId) -> Done<()> {
            unreachable!()
        }
        fn is_open(&self, _: &WindowId) -> bool {
            unreachable!()
        }
        fn close_chat(&self, _: &WindowId) -> Done<()> {
            unreachable!()
        }
        fn release_hidden(&self) -> Done<()> {
            unreachable!()
        }
    }

    /// Nạp lại tiện ích, F24 mở khóa âm thanh, phím trang xin: không ai chờ ba việc này, nhưng cả ba phải chạy tới cùng.
    /// Bản Python nhấn F24 ngay khi trang báo chưa có thao tác; ở đây chỉ nhấn khi trang xin, vì trang tự mở khóa được bằng micro thật.
    #[tokio::test]
    async fn background_work_finishes_and_is_let_go() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("manifest.json"), r#"{"version":"mới"}"#).unwrap();
        let config = Config {
            endpoint: dir.path().join("s"),
            stats: dir.path().join("turns.jsonl"),
            extension_dir: Some(dir.path().into()),
            ..Config::from_env()
        };
        let opened = json!({"x": {"window": "0x1", "token": "t"}});
        std::fs::write(config.pages_file(), opened.to_string()).unwrap();
        let keys = Arc::new(SlowKeys::default());
        let engine = Rc::new(Engine::new(
            config,
            Arc::clone(&keys) as Arc<dyn ChatWindows>,
        ));
        let (tx, mut to_extension) = unbounded_channel();
        let conn = engine.connected(tx);
        let from_page = |mut m: Value| {
            m["host"] = json!("x");
            engine.on_message(conn, object(m));
        };
        LocalSet::new()
            .run_until(async {
                from_page(json!({"type": "tabs", "tabs": [{"host": "x", "token": "t"}], "version": "cũ", "protocol": 3}));
                let a = engine.new_attempt("x", Rc::default(), Pacer::new(2, 0));
                from_page(json!({"type": "need", "id": a.id, "key": "F24"}));
                from_page(json!({"type": "need", "id": a.id, "key": "Return"}));
                sleep(Duration::from_millis(10)).await;
                assert!(keys.pressed.lock().unwrap().is_empty(), "còn đang nhấn");
                let running = Rc::strong_count(&engine);
                assert!(running > 1, "việc đang chạy phải giữ engine lại");
                keys.allowed.store(true, Ordering::Relaxed);
                let end = Instant::now() + Duration::from_secs(5);
                while Rc::strong_count(&engine) > 1 && Instant::now() < end {
                    sleep(Duration::from_millis(5)).await;
                }
            })
            .await;
        assert!(to_extension.try_recv().unwrap().contains("words"));
        assert_eq!(to_extension.try_recv().unwrap(), r#"{"type":"reload"}"#);
        let mut pressed = keys.pressed.lock().unwrap().clone();
        pressed.sort();
        assert_eq!(pressed, ["0x1 F24", "0x1 Return"]);
        assert_eq!(Rc::strong_count(&engine), 1, "xong thì thôi giữ");
    }

    /// Trang kẹt tự tải lại thì tiện ích có thể gửi nốt tình trạng cũ của nó, nên lượt phát lại vào đúng trang sắp mất (L-S9-01). Trang
    /// mới chưa hề được thử, nên phải thử nó rồi mới được báo lỗi.
    #[tokio::test]
    async fn a_page_that_dies_while_reloading_does_not_use_up_the_last_try() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config {
            endpoint: dir.path().join("s"),
            stats: dir.path().join("turns.jsonl"),
            extension_dir: None,
            ..Config::from_env()
        };
        let engine = Rc::new(Engine::new(config, Arc::new(SlowKeys::default())));
        let token = engine.pair("x");
        let (tx, mut to_page) = unbounded_channel();
        let conn = engine.connected(tx);
        let from_page = |mut m: Value| {
            m["host"] = json!("x");
            m["tab"] = json!(token);
            engine.on_message(conn, object(m));
        };
        let usable = || json!({"type": "info", "ready": true, "start": "Dictate"});
        let mut recording = Recording::new();
        for frame in 0..60 {
            // Ngắt quãng: một âm đều liên tục thì bị coi là tiếng ồn nền.
            let loud = if frame / 10 % 2 == 0 { 6000 } else { 0 };
            recording.push(&std::array::from_fn(|i| {
                if i / 24 % 2 == 0 { loud } else { -loud }
            }));
        }
        recording.close();
        let recording = Rc::new(RefCell::new(recording));
        let plan = Some(vec!["x".to_owned(); 2]);
        let turn = engine.new_turn(plan, None, Mode::Dictate, recording, |_| None);
        turn.end();
        let page = async {
            from_page(usable());
            let mut begun = 0;
            while let Some(message) = to_page.recv().await {
                let message: Value = serde_json::from_str(&message).unwrap();
                if message["type"] != "begin" {
                    continue;
                }
                begun += 1;
                let id = &message["id"];
                match begun {
                    1 => {
                        from_page(
                            json!({"type": "error", "id": id, "code": "PAGE_STUCK", "error": "kẹt", "retry": true}),
                        );
                        from_page(
                            json!({"type": "clean", "id": id, "clean": true, "reload": true}),
                        );
                        from_page(usable());
                    }
                    2 => {
                        from_page(json!({"type": "gone"}));
                        from_page(usable()); // trang mới
                    }
                    _ => {
                        from_page(json!({"type": "result", "id": id, "text": "một hai ba"}));
                        from_page(json!({"type": "clean", "id": id, "clean": true}));
                    }
                }
            }
        };
        let drive = LocalSet::new();
        drive.spawn_local(Rc::clone(&engine).drive(Rc::clone(&turn)));
        let result = drive.run_until(async {
            tokio::select! { result = turn.result() => result, () = page => unreachable!() }
        });
        let result = timeout(Duration::from_secs(5), result).await.unwrap();
        assert_eq!(text(&result, "error"), "");
        assert_eq!(text(&result, "text").trim(), "một hai ba");
    }

    /// Store tự cập nhật extension, nên bên nào cũng có thể là bên cũ. Phải nói đúng bên cần cập nhật.
    #[test]
    fn whichever_side_is_too_old_is_named() {
        let engine = Rc::new(Engine::new(
            Config::from_env(),
            Arc::new(SlowKeys::default()),
        ));
        let conn = engine.connected(unbounded_channel().0);
        let refused = |protocol: Value| {
            let tabs = [json!({"host": "x", "token": engine.pair("x")})];
            let tabs = json!({"type": "tabs", "tabs": tabs, "version": "1", "protocol": protocol});
            engine.on_message(conn, tabs.as_object().unwrap().clone());
            engine.plan(None).err().map(|e| e.message)
        };
        let old_extension = Some("tiện ích Chrome quá cũ so với ứng dụng, hãy cập nhật tiện ích");
        let old_app = Some("ứng dụng quá cũ so với tiện ích Chrome, hãy cập nhật ứng dụng");
        assert_eq!(refused(json!(PROTOCOL)), None);
        assert_eq!(refused(json!(PROTOCOL - 1)).as_deref(), old_extension);
        assert_eq!(
            refused(Value::Null).as_deref(),
            old_extension,
            "bản không gửi số nào"
        );
        assert_eq!(refused(json!(PROTOCOL + 1)).as_deref(), old_app);
        assert_eq!(
            refused(json!(PROTOCOL)),
            None,
            "cập nhật xong là dùng được ngay"
        );
    }
}
