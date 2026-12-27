//! Trạng thái của một lượt nói và của một lần thử trên một trang.

use crate::Object;
use crate::desktop::DesktopError;
use crate::history::EntryId;
use serde_json::{Value, json};
use std::cell::{Cell, OnceCell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Instant, SystemTime};
use thiserror::Error;
use tokio::sync::{Notify, watch};
use voice_bridge_core::audio::Recording;
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_core::pacer::Pacer;

/// Lượt nói không thành. `retry`: đáng thử lại, trên trang này hoặc trang khác.
#[derive(Debug, Clone, Error)]
#[error("{message}")]
pub struct Fail {
    pub code: ErrorCode,
    /// Chi tiết cho nhật ký và dòng lệnh. Giao diện không đọc câu này.
    pub message: String,
    pub retry: bool,
}

impl Fail {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            retry: false,
        }
    }

    pub fn retry(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            retry: true,
            ..Self::new(code, message)
        }
    }

    pub(crate) fn to_object(&self) -> Object {
        let mut o =
            object(json!({"type": "error", "code": self.code.as_str(), "error": self.message}));
        if self.retry {
            o.insert("retry".into(), json!(true));
        }
        o
    }
}

impl From<DesktopError> for Fail {
    fn from(e: DesktopError) -> Self {
        let code = match e {
            DesktopError::Unsupported => ErrorCode::Unsupported,
            DesktopError::Command(..) | DesktopError::Refused(_) => ErrorCode::DesktopFailed,
        };
        Self::new(code, e.to_string())
    }
}

pub fn object(v: Value) -> Object {
    match v {
        Value::Object(o) => o,
        _ => Object::new(),
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Dictate,
    /// Người dùng tự bấm nút một lần để dạy.
    Learn,
    /// Ghi lại diễn biến trong trang để chẩn đoán.
    Trace,
}

/// Chỗ của một lượt trong lịch sử.
#[derive(Clone, Copy)]
pub struct Entry {
    pub id: EntryId,
    pub spoken_at: SystemTime,
}

pub struct Turn {
    pub id: u64,
    /// `None`: lượt để thử hoặc chẩn đoán, không ghi vào lịch sử.
    pub entry: Option<Entry>,
    /// Đánh thức nơi báo trạng thái cho giao diện.
    changed: Rc<Notify>,
    /// Các trang sẽ thử, theo thứ tự. Chưa có là còn phải đợi trang mở.
    plan: OnceCell<Vec<String>>,
    pub file: Option<PathBuf>,
    pub mode: Mode,
    pub recording: Rc<RefCell<Recording>>,
    pub warnings: RefCell<Vec<String>>,
    /// Bản chữ tốt nhất tới giờ, khi trang trả ít chữ bất thường.
    pub best: RefCell<Option<Object>>,
    /// Đã phải phát lại vì trang vừa mở bị đứng giữa câu. Mỗi lượt một lần.
    pub replayed: Cell<bool>,
    pub cancelled: Cell<bool>,
    pub started: Instant,
    pub stopped_at: Cell<Option<Instant>>,
    pub first_frame_at: Cell<Option<Instant>>,
    pub closed_at: Cell<Option<Instant>>,
    /// Micro đã mở xong (hoặc lượt đã có kết quả).
    pub ready: watch::Sender<bool>,
    stopped: watch::Sender<bool>,
    result: watch::Sender<Option<Object>>,
    /// Kho lịch sử đã trả lời: `false` là đáng lẽ phải lưu mà không lưu được.
    pub saved: watch::Sender<Option<bool>>,
}

impl Turn {
    pub fn new(
        id: u64,
        entry: Option<Entry>,
        changed: Rc<Notify>,
        plan: Option<Vec<String>>,
        file: Option<PathBuf>,
        mode: Mode,
        recording: Rc<RefCell<Recording>>,
    ) -> Self {
        Self {
            id,
            entry,
            changed,
            plan: plan.map_or_else(OnceCell::new, OnceCell::from),
            file,
            mode,
            recording,
            warnings: RefCell::default(),
            best: RefCell::default(),
            replayed: Cell::new(false),
            cancelled: Cell::new(false),
            started: Instant::now(),
            stopped_at: Cell::new(None),
            first_frame_at: Cell::new(None),
            closed_at: Cell::new(None),
            ready: watch::Sender::new(false),
            stopped: watch::Sender::new(false),
            result: watch::Sender::new(None),
            saved: watch::Sender::new(None),
        }
    }

    pub fn plan(&self) -> &[String] {
        self.plan.get().map_or(&[], Vec::as_slice)
    }

    /// Trang đã mở xong. Chỉ đặt một lần.
    pub fn set_plan(&self, plan: Vec<String>) {
        let _ = self.plan.set(plan);
    }

    /// Nhả phím, hủy, hoặc hết giờ: ngừng thu.
    pub fn end(&self) {
        self.end_at(Instant::now());
    }

    /// `at`: lúc người dùng thật sự nhả phím, có thể sớm hơn lúc biết chuyện đó một chút.
    pub fn end_at(&self, at: Instant) {
        if self.stopped_at.get().is_none() {
            self.stopped_at.set(Some(at));
            self.stopped.send_replace(true);
            self.changed.notify_one();
        }
    }

    pub fn cancel(&self) {
        self.cancelled.set(true);
        self.end();
    }

    pub fn finished(&self) -> bool {
        self.result.borrow().is_some()
    }

    /// Kết quả đầu tiên được giữ, các kết quả sau bỏ qua.
    pub fn finish(&self, mut r: Object) {
        if self.finished() {
            return;
        }
        let millis = |from: Instant, to: Instant| json!((to - from).as_millis() as u64);
        if let Value::Object(ms) = r.entry("ms").or_insert_with(|| json!({})) {
            if let Some(t) = self.stopped_at.get() {
                ms.insert("total".into(), millis(t, Instant::now()));
            }
            if let Some(t) = self.first_frame_at.get() {
                ms.insert("firstFrame".into(), millis(self.started, t));
            }
        }
        let warnings = self.warnings.borrow();
        if !warnings.is_empty() {
            r.insert("warnings".into(), json!(*warnings));
        }
        r.insert(
            "recordedSeconds".into(),
            json!((self.recording.borrow().seconds() * 10.0).round() / 10.0),
        );
        self.result.send_replace(Some(r));
        self.ready.send_replace(true);
        self.changed.notify_one();
    }

    pub fn outcome(&self) -> Option<Object> {
        self.result.borrow().clone()
    }

    pub async fn result(&self) -> Object {
        let mut rx = self.result.subscribe();
        // Người gửi nằm trong chính `self` nên kênh không thể đóng trong lúc chờ.
        rx.wait_for(Option::is_some)
            .await
            .ok()
            .and_then(|r| r.clone())
            .unwrap_or_else(|| Fail::new(ErrorCode::Internal, "lượt nói bị bỏ dở").to_object())
    }

    /// Đã ngừng thu, do người dùng hay do tự hết.
    pub async fn wait_stopped(&self) {
        let _ = self.stopped.subscribe().wait_for(|s| *s).await;
    }

    pub async fn wait_saved(&self) -> bool {
        let mut rx = self.saved.subscribe();
        rx.wait_for(Option::is_some)
            .await
            .is_ok_and(|saved| *saved == Some(true))
    }

    pub async fn wait_ready(&self) {
        let _ = self.ready.subscribe().wait_for(|r| *r).await;
    }
}

/// Một lần thử trên một trang.
pub struct Attempt {
    pub id: u64,
    pub host: String,
    pub recording: Rc<RefCell<Recording>>,
    pub pacer: RefCell<Pacer>,
    /// Trang đang nghe, được gửi tiếng.
    pub hearing: Cell<bool>,
    /// Trang tự đóng micro giữa lượt.
    pub self_closed: Cell<bool>,
    pub segments: Cell<u32>,
    pub hearing_since: Cell<Option<Instant>>,
    pub ended_at: Cell<Option<Instant>>,
    pub reply: RefCell<Option<Object>>,
    /// Trang đã dọn xong.
    pub clean: Cell<bool>,
    pub dead: Cell<bool>,
    pub wake: Notify,
    began: Instant,
}

impl Attempt {
    pub fn new(id: u64, host: &str, recording: Rc<RefCell<Recording>>, pacer: Pacer) -> Self {
        Self {
            id,
            host: host.to_owned(),
            recording,
            pacer: RefCell::new(pacer),
            hearing: Cell::new(false),
            self_closed: Cell::new(false),
            segments: Cell::new(0),
            hearing_since: Cell::new(None),
            ended_at: Cell::new(None),
            reply: RefCell::default(),
            clean: Cell::new(false),
            dead: Cell::new(false),
            wake: Notify::new(),
            began: Instant::now(),
        }
    }

    /// Đồng hồ của lần thử này, ms.
    pub fn clock_ms(&self) -> f64 {
        self.began.elapsed().as_secs_f64() * 1000.0
    }

    pub fn answer(&self, m: Object) {
        self.reply.borrow_mut().get_or_insert(m);
    }

    pub fn failed(&self) -> bool {
        self.reply
            .borrow()
            .as_ref()
            .is_some_and(|m| m.get("type").and_then(Value::as_str) == Some("error"))
    }
}
