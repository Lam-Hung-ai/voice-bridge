//! Bộ điều phối: nhận lệnh, chọn trang, điều khiển từng lần thử, chuyển trang khi hỏng.
//!
//! Chạy trên một luồng. Không giữ `borrow` của `state` qua `.await` (clippy chặn).

use crate::Object;
use crate::config::Config;
use crate::desktop::Desktop;
use crate::mic::Mic;
use crate::turn::{Attempt, Fail, Mode, Turn, error, object};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::io::AsyncReadExt;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::{Mutex, Notify};
use tokio::task::{spawn_blocking, spawn_local};
use tokio::time::{sleep, sleep_until, timeout};
use voice_bridge_core::audio::{FRAME_MS, FRAME_SAMPLES, Frame, HANG};
use voice_bridge_core::pacer::{Pacer, Progress};
use voice_bridge_core::sources::{COOLDOWN, Candidate, host_of, plan, trail_ms};
use voice_bridge_core::text::{drop_final_stop, looks_cut, single_line};

/// Phiên bản giao thức với extension. Chỉ tăng khi đổi theo cách làm bản cũ hỏng; phiên bản extension thì đổi tự do.
const PROTOCOL: u64 = 1;
const TICK: Duration = Duration::from_millis(25);
const FRAME: Duration = Duration::from_millis(FRAME_MS as u64);
/// Nhả phím sớm khi chưa dứt lời: thu thêm tối đa chừng này.
const AFTER_RELEASE: Duration = Duration::from_millis(300);
const LONGEST_TURN: Duration = Duration::from_secs(600);
/// Lệnh dừng tới trước lệnh bắt đầu trong khoảng này là một cú chạm quá nhanh, không phải muốn nói.
const STRAY_STOP: Duration = Duration::from_millis(150);

#[derive(Default)]
struct State {
    conns: HashMap<u64, UnboundedSender<String>>,
    /// Trang -> kết nối đang giữ tab đó. Mỗi profile Chrome có extension là một kết nối.
    owner: HashMap<String, u64>,
    /// Theo thứ tự trang nối tới.
    tabs: Vec<(String, Object)>,
    attempt: Option<Rc<Attempt>>,
    recording: Option<Rc<Turn>>,
    last_turn: Option<Rc<Turn>>,
    last: Option<Object>,
    lost: Option<Instant>,
    extension: Option<String>,
    /// Giao thức của extension đang nối; `None` là chưa có cái nào.
    protocol: Option<u64>,
    /// Extension cài từ Store mà người dùng chưa bấm đồng ý.
    no_consent: bool,
    reloads: u32,
    waiting: u32,
    failed: HashMap<String, Instant>,
    reloading: HashMap<String, Instant>,
    poked: HashMap<(String, String), Instant>,
    stray_stop: Option<Instant>,
    seq: u64,
}

pub struct Engine {
    pub config: Config,
    desktop: Arc<dyn Desktop>,
    state: RefCell<State>,
    /// Một lượt điều khiển trang tại một thời điểm; lượt sau vẫn đang được thu.
    page: Mutex<()>,
    tabs_changed: Notify,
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
    pub fn new(config: Config, desktop: Arc<dyn Desktop>) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);
        Self {
            config,
            desktop,
            state: RefCell::new(State {
                seq: seed, // số lượt không trùng với lần chạy trước mà trang còn nhớ
                ..State::default()
            }),
            page: Mutex::new(()),
            tabs_changed: Notify::new(),
        }
    }

    // ---------- extension ----------

    pub fn connected(&self, tx: UnboundedSender<String>) -> u64 {
        let mut s = self.state.borrow_mut();
        s.seq += 1;
        let id = s.seq;
        s.conns.insert(id, tx);
        id
    }

    pub fn disconnected(&self, id: u64) {
        let mut s = self.state.borrow_mut();
        s.conns.remove(&id);
        let mine: Vec<String> = s
            .owner
            .iter()
            .filter(|(_, c)| **c == id)
            .map(|(h, _)| h.clone())
            .collect();
        for h in &mine {
            s.drop_tab(h);
        }
        if !mine.is_empty() {
            s.lost = Some(Instant::now());
        }
        if let Some(a) = s.attempt.as_ref().filter(|a| mine.contains(&a.host)) {
            a.lost("mất kết nối với tiện ích");
        }
    }

    pub fn ping(&self) {
        for tx in self.state.borrow().conns.values() {
            let _ = tx.send(r#"{"type":"ping"}"#.into());
        }
    }

    /// Trang không còn kết nối thì tin bị bỏ; `disconnected` đã báo lỗi cho lượt đang chạy.
    fn send(&self, host: &str, message: &Value) {
        let s = self.state.borrow();
        if let Some(tx) = s.owner.get(host).and_then(|c| s.conns.get(c)) {
            let _ = tx.send(message.to_string());
        }
    }

    pub fn on_message(self: &Rc<Self>, conn: u64, m: Object) {
        let host = text(&m, "host").to_owned();
        let current = self.state.borrow().attempt.clone();
        match text(&m, "type") {
            "tabs" => self.on_tabs(conn, &m),
            "info" => {
                let mut s = self.state.borrow_mut();
                s.owner.insert(host.clone(), conn);
                let tab = ["ready", "active", "start", "mic", "visible"]
                    .map(|k| (k.to_owned(), m.get(k).cloned().unwrap_or(Value::Null)))
                    .into_iter()
                    .collect();
                s.set_tab(&host, tab);
            }
            "gone" => {
                let mut s = self.state.borrow_mut();
                if s.owner.get(&host) != Some(&conn) {
                    return;
                }
                s.drop_tab(&host);
                if let Some(a) = current.filter(|a| a.host == host) {
                    a.lost("tab đã đóng hoặc tải lại");
                }
            }
            "draft" => self.save_draft(&host, text(&m, "text")),
            "state" => log!("· {}", text(&m, "state")),
            kind => {
                let Some(a) = current.filter(|a| m.get("id") == Some(&json!(a.id))) else {
                    return;
                };
                let progress = kind == "pos";
                self.on_attempt(&a, m);
                if progress {
                    return; // 50 tin mỗi giây: không đánh thức vòng điều khiển
                }
            }
        }
        if let Some(a) = &self.state.borrow().attempt {
            a.wake.notify_one();
        }
    }

    fn on_tabs(&self, conn: u64, m: &Object) {
        let mut s = self.state.borrow_mut();
        let hosts: Vec<String> = m
            .get("hosts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|h| !within(s.reloading.get(*h), Duration::from_secs(1)))
            .map(str::to_owned)
            .collect();
        let gone: Vec<String> = s
            .owner
            .iter()
            .filter(|(h, c)| **c == conn && !hosts.contains(h))
            .map(|(h, _)| h.clone())
            .collect();
        for h in gone {
            s.drop_tab(&h);
        }
        for h in &hosts {
            s.owner.insert(h.clone(), conn);
            if !s.tabs.iter().any(|(t, _)| t == h) {
                s.tabs.push((h.clone(), Object::new()));
            }
        }
        let version = text(m, "version");
        if !hosts.is_empty() || s.extension.is_none() {
            s.extension = Some(version.to_owned());
            s.protocol = Some(number(m, "protocol") as u64);
            s.no_consent = m.get("consent") == Some(&json!(false));
        }
        // Chỉ khi nạp tay lúc phát triển: mã trên đĩa mới hơn bản đang chạy.
        if let Some(on_disk) = self.extension_on_disk()
            && on_disk != version
            && s.reloads < 4
        {
            s.reloads += 1;
            log!("· nạp lại tiện ích: {version} -> {on_disk}");
            if let Some(tx) = s.conns.get(&conn) {
                let _ = tx.send(r#"{"type":"reload"}"#.into());
            }
        }
        drop(s);
        self.tabs_changed.notify_waiters();
    }

    fn extension_on_disk(&self) -> Option<String> {
        let manifest = self.config.extension_dir.as_ref()?.join("manifest.json");
        let m: Value = serde_json::from_slice(&std::fs::read(manifest).ok()?).ok()?;
        Some(m.get("version")?.as_str()?.to_owned())
    }

    fn on_attempt(self: &Rc<Self>, a: &Rc<Attempt>, m: Object) {
        match text(&m, "type") {
            "pos" => {
                let progress = Progress {
                    seq: number(&m, "i") as usize,
                    gaps: number(&m, "gaps") as usize,
                    lead: number(&m, "lead"),
                    want: number(&m, "want"),
                };
                let rec = a.recording.borrow();
                a.pacer.borrow_mut().report(progress, &rec, a.clock_ms());
            }
            "trace" => {
                // Người dùng tự gọi lệnh `trace` để chẩn đoán, và được báo trước là nó có thể chứa nội dung nói.
                for row in m
                    .get("trace")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    log!("  {:>6} {}", row[0], row[1].as_str().unwrap_or_default());
                }
            }
            "need" => {
                let (e, host, key) = (Rc::clone(self), a.host.clone(), text(&m, "key").to_owned());
                spawn_local(async move { e.press_key(&host, &key).await });
            }
            "mic" if flag(&m, "open") => {
                a.self_closed.set(false);
                if a.hearing_since.get().is_none() {
                    a.hearing_since.set(Some(Instant::now()));
                }
                a.segments.set(a.segments.get() + 1);
                a.hearing.set(true);
            }
            "mic" => {
                a.hearing.set(false);
                a.self_closed.set(true);
                a.pacer.borrow_mut().rewind(&a.recording.borrow());
                log!("· trang tự đóng micro giữa lượt, sẽ mở lại khi còn tiếng nói");
            }
            "result" | "learned" | "error" => a.answer(m),
            "clean" => {
                a.clean.set(true);
                if flag(&m, "reload") {
                    let mut s = self.state.borrow_mut();
                    s.tabs.retain(|(h, _)| *h != a.host);
                    s.reloading.insert(a.host.clone(), Instant::now());
                }
                if !flag(&m, "clean") {
                    log!("! chưa dọn được ô nhập {}", a.host);
                }
            }
            "late" => {
                log!("! trang ra thêm chữ sau khi đã trả; lượt sau sẽ chờ lâu hơn");
                if let Some(last) = &mut self.state.borrow_mut().last {
                    last.insert("text_muon".into(), json!(text(&m, "text")));
                }
            }
            _ => {}
        }
    }

    /// Chữ người dùng gõ dở trong ô nhập của trang chat: lưu lại trước khi trang dọn ô đó.
    fn save_draft(&self, host: &str, draft: &str) {
        let path = self.config.stats.with_file_name("o-nhap-cu.txt");
        let written = private_append(&path).and_then(|mut f| writeln!(f, "--- {host}\n{draft}"));
        match written {
            Ok(()) => log!("· ô nhập có sẵn chữ, đã sao lưu vào {}", path.display()),
            Err(e) => log!("! không sao lưu được chữ có sẵn trong ô nhập: {e}"),
        }
    }

    /// Phím thật từ hệ điều hành vào cửa sổ ẩn, khi trang bỏ qua cú bấm do mã tạo.
    async fn press_key(&self, host: &str, key: &str) {
        let slot = (host.to_owned(), key.to_owned());
        {
            let mut s = self.state.borrow_mut();
            if within(s.poked.get(&slot), Duration::from_millis(300)) {
                return;
            }
            s.poked.insert(slot, Instant::now());
        }
        let (desktop, windows) = (Arc::clone(&self.desktop), self.config.windows_file());
        let (h, k) = (host.to_owned(), key.to_owned());
        let done = spawn_blocking(move || {
            let known: HashMap<String, String> =
                serde_json::from_slice(&std::fs::read(windows).ok()?).ok()?;
            Some(desktop.press_key(known.get(&h)?, &k))
        })
        .await;
        let Ok(Some(done)) = done else {
            return; // không phải cửa sổ do ta mở, nên không có gì để gửi phím tới
        };
        log!(
            "· gửi phím {key} tới {host}: {}",
            if done.is_ok() {
                "được"
            } else {
                "không được"
            }
        );
    }

    async fn wait_tab(&self, host: &str, limit: Duration) -> bool {
        let there = || self.state.borrow().tabs.iter().any(|(h, _)| h == host);
        let _ = timeout(limit, async {
            while !there() {
                self.tabs_changed.notified().await;
            }
        })
        .await;
        there()
    }

    // ---------- thu ----------

    async fn capture(self: Rc<Self>, t: Rc<Turn>) {
        if let Err(e) = self.record(&t).await {
            if t.recording.borrow().is_empty() {
                t.finish(error(e.message));
                t.cancel();
            } else {
                t.warnings.borrow_mut().push(e.message);
            }
            t.end();
        }
        t.recording.borrow_mut().close();
        t.closed_at.set(Some(Instant::now()));
        if t.file.is_some() {
            self.state.borrow_mut().release(&t);
        }
    }

    async fn record(&self, t: &Turn) -> Result<(), Fail> {
        let mut source = match &t.file {
            Some(path) => Source::file(path).await?,
            None => Source::Mic(Box::new(Mic::open().await?)),
        };
        t.ready.send_replace(true);
        let result = Self::take_frames(&mut source, t).await;
        if let Source::Mic(mic) = source {
            mic.close().await;
        }
        result
    }

    async fn take_frames(source: &mut Source, t: &Turn) -> Result<(), Fail> {
        let mut after_stop = 0;
        loop {
            let frame = source.next(t).await?;
            if t.first_frame_at.get().is_none() {
                t.first_frame_at.set(Some(Instant::now()));
            }
            t.recording.borrow_mut().push(&frame);
            if t.cancelled.get() {
                return Ok(());
            }
            if t.started.elapsed() > LONGEST_TURN && t.stopped_at.get().is_none() {
                t.warnings.borrow_mut().push("quá 10 phút, tự dừng".into());
                t.end();
            }
            let Some(stopped) = t.stopped_at.get() else {
                continue;
            };
            after_stop += 1;
            if after_stop < 3 {
                continue; // tiếng nói ngay trước lúc nhả phím còn nằm trong bộ đệm của micro
            }
            let mut rec = t.recording.borrow_mut();
            rec.set_stopping();
            if rec.len() - rec.loud_end() >= HANG || stopped.elapsed() > AFTER_RELEASE {
                return Ok(());
            }
        }
    }

    // ---------- điều khiển ----------

    async fn drive(self: Rc<Self>, t: Rc<Turn>) {
        self.state.borrow_mut().waiting += 1;
        let _page = self.page.lock().await;
        self.state.borrow_mut().waiting -= 1;
        if t.stopped_at.get().is_none() {
            t.wait_ready().await; // chưa có micro thì đừng đụng tới trang
        }
        let mut last_error = String::new();
        let mut empty = 0;
        let same_site = t.plan.windows(2).all(|w| w[0] == w[1]);
        for (n, host) in t.plan.iter().enumerate() {
            if t.cancelled.get() {
                break;
            }
            let Err(e) = self.attempt(&t, host, n).await else {
                return;
            };
            log!("! {host}: {}", e.message);
            let mut s = self.state.borrow_mut();
            s.failed.insert(host.clone(), Instant::now());
            empty += u32::from(e.message.contains("không trả chữ"));
            last_error = e.message;
            if empty == 2 {
                last_error = "hai trang đều không nghe ra lời nào".into();
                s.failed.remove(host);
                s.failed.remove(&t.plan[0]);
                break;
            }
            if !e.retry && same_site {
                break;
            }
        }
        if let Some(mut best) = t.best.take().filter(|_| !t.cancelled.get()) {
            best.insert("nghi_thieu".into(), json!(true));
            return self.deliver(&t, best);
        }
        t.finish(error(if t.cancelled.get() {
            "đã hủy".into()
        } else {
            last_error
        }));
        if t.file.is_some() {
            t.cancel();
        }
    }

    async fn attempt(self: &Rc<Self>, t: &Turn, host: &str, n: usize) -> Result<(), Fail> {
        let patient = {
            let s = self.state.borrow();
            n > 0
                || within(s.reloading.get(host), Duration::from_secs(15))
                || within(s.lost.as_ref(), Duration::from_secs(10))
        };
        let limit = Duration::from_millis(if patient { 12_000 } else { 500 });
        if !self.wait_tab(host, limit).await {
            return Err(Fail::retry(format!("tab {host} không còn kết nối")));
        }
        let trail = self.config.trail_ms.unwrap_or_else(|| trail_ms(host));
        let pacer = Pacer::new(self.config.tail_frames, trail);
        let a = self.new_attempt(host, Rc::clone(&t.recording), pacer);
        spawn_local(Rc::clone(self).pump(Rc::clone(&a)));
        let result = self.converse(t, &a, n).await;
        if result.is_err() {
            self.tick(&a, "cancel", false);
        }
        a.dead.set(true);
        self.state.borrow_mut().attempt = None;
        result
    }

    fn new_attempt(
        &self,
        host: &str,
        recording: Rc<RefCell<voice_bridge_core::audio::Recording>>,
        pacer: Pacer,
    ) -> Rc<Attempt> {
        let mut s = self.state.borrow_mut();
        s.seq += 1;
        let a = Rc::new(Attempt::new(s.seq, host, recording, pacer));
        s.attempt = Some(Rc::clone(&a));
        a
    }

    /// Ra lệnh bằng trạng thái mong muốn, lặp lại mỗi nhịp: lệnh bị mất thì nhịp sau bù.
    fn tick(&self, a: &Attempt, want: &str, next: bool) {
        self.send(
            &a.host,
            &json!({"type": "tick", "id": a.id, "host": a.host, "want": want, "next": next}),
        );
    }

    async fn converse(&self, t: &Turn, a: &Attempt, n: usize) -> Result<(), Fail> {
        let begun = Instant::now();
        let mut limit: Option<Instant> = None;
        let mut backlog = None;
        self.send(
            &a.host,
            &json!({"type": "begin", "id": a.id, "host": a.host, "input": "page",
                "learn": t.mode == Mode::Learn, "trace": t.mode == Mode::Trace}),
        );
        loop {
            let want = {
                let rec = a.recording.borrow();
                let pacer = a.pacer.borrow();
                if t.stopped_at.get().is_some() && backlog.is_none() {
                    backlog = Some((rec.len() - pacer.pos()) * FRAME_MS);
                }
                if t.cancelled.get() || (rec.closed() && !rec.has_speech()) {
                    "cancel"
                } else if a.self_closed.get() {
                    match (rec.loud_end() > pacer.pos(), rec.closed()) {
                        (true, _) => "more",
                        (false, true) => "end",
                        (false, false) => "run",
                    }
                } else if pacer.drained() {
                    "end"
                } else {
                    "run"
                }
            };
            if want == "cancel" {
                t.finish(error(if t.cancelled.get() {
                    "đã hủy"
                } else {
                    "không có tiếng nói nào trong lượt này"
                }));
            }
            if matches!(want, "end" | "cancel") && a.ended_at.get().is_none() {
                a.ended_at.set(Some(Instant::now()));
                limit = Some(Instant::now() + Duration::from_secs(35));
            }
            let next = self.state.borrow().waiting > 0;
            self.tick(a, want, next);
            if !t.finished() && a.reply.borrow().is_some() && !self.accept(t, a, n, begun, backlog)
            {
                break;
            }
            if a.clean.get() {
                break; // xét sau câu trả lời: hai tin có thể về cùng lúc
            }
            if a.reply.borrow().is_some() {
                let soon = Instant::now() + Duration::from_secs(12);
                limit = Some(limit.map_or(soon, |l| l.min(soon)));
            } else if a.hearing_since.get().is_none()
                && t.mode != Mode::Learn
                && begun.elapsed() > Duration::from_secs(15)
            {
                return Err(Fail::retry("trang không phản hồi"));
            }
            if limit.is_some_and(|l| Instant::now() > l) {
                if t.finished() {
                    break;
                }
                return Err(Fail::retry("hết giờ chờ trang"));
            }
            let _ = timeout(TICK, a.wake.notified()).await;
        }
        if t.finished() {
            return Ok(());
        }
        let failure = {
            let reply = a.reply.borrow();
            reply
                .as_ref()
                .filter(|m| m.contains_key("error"))
                .map_or_else(
                    || Fail::retry("trang kết thúc bất thường"),
                    |m| Fail {
                        message: text(m, "error").into(),
                        retry: flag(m, "retry"),
                    },
                )
        };
        a.dead.set(true);
        let end = Instant::now() + Duration::from_secs(6);
        while !a.clean.get() && Instant::now() < end {
            self.tick(a, "cancel", false); // để trang dọn xong rồi mới thử lại
            sleep(Duration::from_millis(30)).await;
        }
        Err(failure)
    }

    /// Xét câu trả lời của trang. `false`: không dùng được, phải thử lại.
    fn accept(
        &self,
        t: &Turn,
        a: &Attempt,
        n: usize,
        begun: Instant,
        backlog: Option<usize>,
    ) -> bool {
        if a.failed() {
            return false;
        }
        let reply = a.reply.borrow().clone().unwrap_or_default();
        let learn = t.mode == Mode::Learn;
        if text(&reply, "text").is_empty() && !learn {
            let hint = if text(&reply, "audioContext") == "suspended" {
                ": bộ xử lý âm thanh của trang đang bị khóa, hãy click vào trang một lần"
            } else {
                ""
            };
            a.reply
                .replace(Some(retry(format!("trang không trả chữ nào{hint}"))));
            return false;
        }
        let mut r = self.pack(t, a, &reply, begun, backlog);
        let length = |r: &Object| text(r, "text").chars().count();
        if let Some(best) = t.best.take().filter(|b| length(b) > length(&r)) {
            r = best;
        }
        let rec = a.recording.borrow();
        if !learn && looks_cut(text(&r, "text"), &rec) {
            let elsewhere = t.plan.get(n + 1).is_some_and(|h| *h != a.host);
            if elsewhere && rec.seconds() < 20.0 {
                let chars = text(&r, "text").chars().count();
                t.best.replace(Some(r));
                a.reply
                    .replace(Some(retry(format!("nghi thiếu chữ ({chars} ký tự)"))));
                return false;
            }
            r.insert("nghi_thieu".into(), json!(true));
        }
        drop(rec);
        self.deliver(t, r);
        true
    }

    fn pack(
        &self,
        t: &Turn,
        a: &Attempt,
        m: &Object,
        begun: Instant,
        backlog: Option<usize>,
    ) -> Object {
        let rec = a.recording.borrow();
        let pacer = a.pacer.borrow();
        let stats = &pacer.stats;
        let mut r: Object = [
            "type",
            "recipe",
            "warn",
            "api",
            "uses",
            "audioContext",
            "chot",
            "mo_khoa",
        ]
        .into_iter()
        .filter_map(|k| Some((k.to_owned(), m.get(k).filter(|v| !v.is_null())?.clone())))
        .collect();
        let clean = single_line(text(m, "text"));
        let clean = drop_final_stop(&clean);
        r.insert("text".into(), json!(clean));
        r.insert("trang".into(), json!(a.host));
        let since = |from: Option<Instant>, to: Option<Instant>| match (from, to) {
            (Some(a), Some(b)) => millis(b - a),
            _ => Value::Null,
        };
        let mut ms = m
            .get("ms")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        ms.insert("mo_mic".into(), since(Some(begun), a.hearing_since.get()));
        ms.insert("ton_dong".into(), json!(backlog));
        ms.insert("xa".into(), since(t.stopped_at.get(), a.ended_at.get()));
        ms.insert(
            "thu_them".into(),
            since(t.stopped_at.get(), t.closed_at.get()),
        );
        r.insert("ms".into(), Value::Object(ms));
        let (floor, top) = rec.floor_and_top();
        r.insert("nen_giong".into(), json!([floor.round(), top.round()]));
        r.insert("bo_im_lang_ms".into(), json!(stats.skipped * FRAME_MS));
        let spoken = ((rec.loud_frames() * FRAME_MS) as f64 / 1000.0).max(0.5);
        let rate = clean.chars().count() as f64 / spoken; // ký tự trên giây có tiếng
        r.insert("nhip_chu".into(), json!((rate * 10.0).round() / 10.0));
        if stats.gaps > 0 {
            r.insert("hut_tieng".into(), json!(stats.gaps));
        }
        if let Some((lo, hi)) = stats.lead {
            r.insert("dem_trang_ms".into(), json!([lo.round(), hi.round()]));
        }
        r.insert("dem_dat_ms".into(), json!(stats.want));
        r.insert("hut_luc_im".into(), json!(stats.quiet_gaps));
        if a.host != t.plan[0] {
            r.insert(
                "chuyen_trang".into(),
                json!(format!("{} -> {}", t.plan[0], a.host)),
            );
        }
        r.insert("so_doan".into(), json!(a.segments.get()));
        r
    }

    fn deliver(&self, t: &Turn, r: Object) {
        let host = text(&r, "trang").to_owned();
        t.finish(r.clone());
        let Some(done) = t.outcome() else { return };
        let total = done["ms"]["tong"].as_f64().unwrap_or(0.0) / 1000.0;
        log!(
            "✓ {host}  {total:.2} giây  {} ký tự",
            text(&done, "text").chars().count()
        );
        self.write_stats(&host, &done);
        let mut s = self.state.borrow_mut();
        s.failed.remove(&host);
        s.last = Some(done);
    }

    /// Chỉ ghi số đo, không ghi nội dung nói.
    fn write_stats(&self, host: &str, r: &Object) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let row = json!({"luc": now, "trang": host, "giay_noi": r["giay_noi"], "so_doan": r["so_doan"],
            "nhip": r["nhip_chu"], "nen_giong": r["nen_giong"], "chot": r.get("chot"), "ms": r["ms"]});
        if let Err(e) = private_append(&self.config.stats).and_then(|mut f| writeln!(f, "{row}")) {
            log!("! không ghi được số đo: {e}");
        }
    }

    /// Đưa tiếng vào trang trong lúc nó đang nghe.
    async fn pump(self: Rc<Self>, a: Rc<Attempt>) {
        while !a.dead.get() {
            sleep(Duration::from_millis(5)).await;
            if !a.hearing.get() {
                continue;
            }
            let rec = a.recording.borrow();
            let mut pacer = a.pacer.borrow_mut();
            while let Some(s) = pacer.next(&rec, a.clock_ms()) {
                self.send(
                    &a.host,
                    &json!({"type": "pcm", "id": a.id, "host": a.host, "n": s.seq, "first": s.first,
                        "waiting": s.waiting_ms, "d": encode(rec.frame(s.frame))}),
                );
            }
            if pacer.check(&rec, a.clock_ms()) {
                a.wake.notify_one();
            }
        }
    }

    // ---------- lệnh ----------

    fn plan(&self, site: Option<&str>) -> Result<Vec<String>, Fail> {
        let s = self.state.borrow();
        match s.protocol {
            Some(p) if p < PROTOCOL => {
                return Err(Fail::new(
                    "tiện ích Chrome quá cũ so với ứng dụng, hãy cập nhật tiện ích",
                ));
            }
            Some(p) if p > PROTOCOL => {
                return Err(Fail::new(
                    "ứng dụng quá cũ so với tiện ích Chrome, hãy cập nhật ứng dụng",
                ));
            }
            _ => {}
        }
        if s.no_consent {
            return Err(Fail::new(
                "tiện ích Chrome chưa được bật: mở trang giới thiệu của tiện ích Voice bridge và bấm đồng ý",
            ));
        }
        if s.tabs.is_empty() && !within(s.lost.as_ref(), Duration::from_secs(10)) {
            return Err(Fail::new(
                "tiện ích chưa kết nối (đã nạp ở chrome://extensions và chạy `open` chưa?)",
            ));
        }
        if let Some(site) = site {
            let host = host_of(site);
            let known = s.tabs.iter().any(|(h, _)| h == host);
            let coming = within(s.reloading.get(host), Duration::from_secs(15));
            if !s.tabs.is_empty() && !known && !coming {
                let open: Vec<&str> = s.tabs.iter().map(|(h, _)| h.as_str()).collect();
                return Err(Fail::new(format!(
                    "chưa mở tab {host}; đang có: {}",
                    open.join(", ")
                )));
            }
            return Ok(vec![host.into(); 2]);
        }
        if s.tabs.is_empty() {
            return Ok(vec![host_of("claude").into(); 2]); // vừa mất kết nối: chờ trang ưu tiên quay lại
        }
        Ok(plan(
            s.tabs
                .iter()
                .map(|(host, tab)| Candidate {
                    host,
                    usable: tab.get("ready") != Some(&json!(false))
                        && (tab.is_empty() || !text(tab, "start").is_empty()),
                    failed_recently: within(s.failed.get(host), COOLDOWN),
                })
                .collect(),
        ))
    }

    fn begin(self: &Rc<Self>, plan: Vec<String>, file: Option<PathBuf>, mode: Mode) -> Rc<Turn> {
        let t = Rc::new(Turn::new(plan, file, mode));
        {
            // Ghi nhận lượt ngay, trước mọi bước chờ: lệnh dừng tới sát sau vẫn thấy lượt để dừng.
            let mut s = self.state.borrow_mut();
            s.recording = Some(Rc::clone(&t));
            s.last_turn = Some(Rc::clone(&t));
        }
        spawn_local(Rc::clone(self).capture(Rc::clone(&t)));
        spawn_local(Rc::clone(self).drive(Rc::clone(&t)));
        t
    }

    pub async fn command(self: &Rc<Self>, c: Object) -> Result<Object, Fail> {
        let site = c.get("site").and_then(Value::as_str);
        let file = c.get("file").and_then(Value::as_str).map(PathBuf::from);
        match text(&c, "op") {
            "status" => Ok(self.status()),
            "last" => {
                let last = self.state.borrow().last.clone();
                last.ok_or_else(|| Fail::new("chưa có lượt nào"))
            }
            "start" => self.start(site).await,
            op @ ("file" | "learn" | "trace") => {
                self.must_be_free()?;
                let mode = match op {
                    "learn" => Mode::Learn,
                    "trace" => Mode::Trace,
                    _ => Mode::Dictate,
                };
                let mut plan = self.plan(site)?;
                if mode != Mode::Dictate {
                    plan.truncate(1);
                }
                Ok(self.begin(plan, file, mode).result().await)
            }
            op @ ("stop" | "cancel") => {
                let current = self.state.borrow().recording.clone();
                // Nhả phím không được cắt ngang một lượt đọc từ file.
                let Some(t) = current.filter(|t| op == "cancel" || t.file.is_none()) else {
                    self.state.borrow_mut().stray_stop = Some(Instant::now());
                    return Err(Fail::new("chưa bắt đầu"));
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
                    .ok_or_else(|| Fail::new("chưa có lượt nào để phát lại"))?;
                let again = Turn::replay(
                    self.plan(site)?,
                    None,
                    Mode::Dictate,
                    Rc::clone(&old.recording),
                );
                again.end();
                let t = Rc::new(again);
                self.state.borrow_mut().last_turn = Some(Rc::clone(&t));
                Rc::clone(self).drive(Rc::clone(&t)).await;
                Ok(t.result().await)
            }
            op @ ("inspect" | "forget") => self.ask_page(op, site).await,
            "key" => {
                let host = self.first_host(site)?;
                self.send(&host, &json!({"type": "focus", "id": 0, "host": host}));
                sleep(Duration::from_millis(100)).await;
                self.press_key(&host, text(&c, "file")).await;
                Ok(object(json!({"type": "ok"})))
            }
            op => Err(Fail::new(format!("lệnh lạ: {op}"))),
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
            json!({"type": "status", "tien_ich": !s.conns.is_empty(), "ban_tien_ich": s.extension, "tab": tabs,
            "dang_thu": s.recording.is_some(), "dang_xu_ly": s.attempt.is_some()}),
        )
    }

    fn must_be_free(&self) -> Result<(), Fail> {
        match self.state.borrow().recording {
            Some(_) => Err(Fail::new("đang thu một lượt khác")),
            None => Ok(()),
        }
    }

    async fn start(self: &Rc<Self>, site: Option<&str>) -> Result<Object, Fail> {
        self.must_be_free()?;
        if within(
            self.state.borrow_mut().stray_stop.take().as_ref(),
            STRAY_STOP,
        ) {
            return Err(Fail::new("chạm quá nhanh, hãy giữ phím trong lúc nói"));
        }
        let t = self.begin(self.plan(site)?, None, Mode::Dictate);
        t.wait_ready().await;
        if t.recording.borrow().closed() || t.cancelled.get() {
            // Micro không mở được: lượt đã kết thúc với lỗi, trả chỗ cho lượt sau.
            if self.state.borrow_mut().release(&t) {
                return Ok(t.result().await);
            }
        }
        log!("● đang nghe");
        Ok(object(json!({"type": "ok"})))
    }

    fn first_host(&self, site: Option<&str>) -> Result<String, Fail> {
        let hosts = self.plan(site)?;
        hosts
            .into_iter()
            .next()
            .ok_or_else(|| Fail::new("chưa mở trang nào"))
    }

    async fn ask_page(self: &Rc<Self>, op: &str, site: Option<&str>) -> Result<Object, Fail> {
        if self.state.borrow().attempt.is_some() {
            return Err(Fail::new("đang bận"));
        }
        let host = self.first_host(site)?;
        let a = self.new_attempt(&host, Rc::default(), Pacer::new(0, 0));
        self.send(&host, &json!({"type": op, "id": a.id, "host": host}));
        let _ = timeout(Duration::from_secs(5), async {
            while a.reply.borrow().is_none() {
                a.wake.notified().await;
            }
        })
        .await;
        self.state.borrow_mut().attempt = None;
        a.reply
            .take()
            .ok_or_else(|| Fail::new("trang không trả lời"))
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
            None => self.tabs.push((host.to_owned(), tab)),
        }
    }

    fn drop_tab(&mut self, host: &str) {
        self.owner.remove(host);
        self.tabs.retain(|(h, _)| h != host);
    }
}

impl Attempt {
    fn lost(&self, why: &str) {
        self.answer(retry(why));
        self.clean.set(true);
        self.wake.notify_one();
    }
}

fn retry(message: impl Into<String>) -> Object {
    let mut m = error(message);
    m.insert("retry".into(), json!(true));
    m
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

fn encode(frame: Option<&Frame>) -> String {
    let silence = [0; FRAME_SAMPLES];
    let bytes: Vec<u8> = frame
        .unwrap_or(&silence)
        .iter()
        .flat_map(|s| s.to_le_bytes())
        .collect();
    BASE64.encode(bytes)
}

/// Tiếng tới từ micro, hoặc từ một tệp phát đúng nhịp như người nói thật (để đo và thử).
enum Source {
    Mic(Box<Mic>),
    File {
        samples: Vec<i16>,
        began: Instant,
        next: usize,
    },
}

impl Source {
    async fn file(path: &std::path::Path) -> Result<Self, Fail> {
        let unreadable = || Fail::new("không đọc được file âm thanh");
        let mut ffmpeg = tokio::process::Command::new("ffmpeg")
            .args(["-loglevel", "error", "-i"])
            .arg(path)
            .args(["-f", "s16le", "-ar", "48000", "-ac", "1", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| unreadable())?;
        let mut bytes = Vec::new();
        if let Some(out) = &mut ffmpeg.stdout {
            out.read_to_end(&mut bytes)
                .await
                .map_err(|_| unreadable())?;
        }
        let samples: Vec<i16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| i16::from_le_bytes(*b))
            .collect();
        if samples.len() < FRAME_SAMPLES {
            return Err(unreadable());
        }
        Ok(Self::File {
            samples,
            began: Instant::now(),
            next: 0,
        })
    }

    async fn next(&mut self, t: &Turn) -> Result<Box<Frame>, Fail> {
        match self {
            Self::Mic(mic) => mic.next().await,
            Self::File {
                samples,
                began,
                next,
            } => {
                *next += 1;
                sleep_until((*began + FRAME * *next as u32).into()).await;
                let from = (*next - 1) * FRAME_SAMPLES;
                let frame = samples
                    .get(from..from + FRAME_SAMPLES)
                    .and_then(|s| Frame::try_from(s).ok());
                if frame.is_none() {
                    t.end(); // hết file coi như nhả phím
                }
                Ok(Box::new(frame.unwrap_or([0; FRAME_SAMPLES])))
            }
        }
    }
}

#[cfg(test)]
mod tests {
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

    impl Desktop for SlowKeys {
        fn active_window(&self) -> Option<WindowId> {
            None
        }
        fn paste(&self, _: &str) -> Done<()> {
            unreachable!()
        }
        fn copy(&self, _: &str) -> Done<()> {
            unreachable!()
        }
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
        fn close_chat(&self, _: &WindowId) -> Done<()> {
            unreachable!()
        }
        fn release_hidden(&self) -> Done<()> {
            unreachable!()
        }
        fn notify(&self, _: &str, _: &str, _: u32) -> Done<()> {
            unreachable!()
        }
        fn dismiss_notification(&self) -> Done<()> {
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
            extension_dir: Some(dir.path().into()),
            ..Config::from_env()
        };
        std::fs::write(config.windows_file(), r#"{"x":"0x1"}"#).unwrap();
        let keys = Arc::new(SlowKeys::default());
        let engine = Rc::new(Engine::new(config, Arc::clone(&keys) as Arc<dyn Desktop>));
        let (tx, mut to_extension) = unbounded_channel();
        let conn = engine.connected(tx);
        let from_page = |m: Value| engine.on_message(conn, m.as_object().unwrap().clone());
        LocalSet::new()
            .run_until(async {
                from_page(json!({"type": "tabs", "hosts": ["x"], "version": "cũ", "protocol": 1}));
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
        assert_eq!(to_extension.try_recv().unwrap(), r#"{"type":"reload"}"#);
        let mut pressed = keys.pressed.lock().unwrap().clone();
        pressed.sort();
        assert_eq!(pressed, ["0x1 F24", "0x1 Return"]);
        assert_eq!(Rc::strong_count(&engine), 1, "xong thì thôi giữ");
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
            let tabs =
                json!({"type": "tabs", "hosts": ["x"], "version": "1", "protocol": protocol});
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
