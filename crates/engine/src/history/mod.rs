//! Lịch sử các câu đã nói, chỉ trên máy này: chữ để tìm lại, âm thanh để thử lại và khôi phục (docs/08, mục 6).
//!
//! Mọi việc chạm đĩa nằm trên một thread riêng, nhận việc theo thứ tự. Đĩa đầy, chậm hay hỏng thì lượt nói vẫn chạy như
//! thường, chỉ có câu đó không được lưu.

mod store;

use crate::settings::KeepHistory;
use crate::turn::Fail;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant, SystemTime};
use store::{Store, StoreError};
use tokio::sync::{oneshot, watch};
use tokio::time::timeout;
use voice_bridge_core::audio::{Frame, Recording};
use voice_bridge_core::error_code::ErrorCode;

/// Tăng dần theo thời gian, luôn nhỏ hơn 2^53. Cùng dãy số với lượt nói.
pub type EntryId = u64;

const PURGE_EVERY: Duration = Duration::from_secs(3600);
/// Tắt ứng dụng thì đợi ghi nốt tối đa chừng này.
const LAST_WRITES: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HistoryPage {
    /// Mới nhất trước.
    pub entries: Vec<HistoryEntry>,
    /// Còn câu cũ hơn.
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: EntryId,
    /// Lúc bắt đầu nói, ms từ 1970.
    pub at: u64,
    /// `None`: không còn bản thu, nên không thử lại được.
    pub audio_seconds: Option<f64>,
    #[serde(flatten)]
    pub content: EntryContent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum EntryContent {
    Spoken {
        text: String,
        host: String,
        maybe_incomplete: bool,
    },
    Failed {
        /// Một mã trong `voice_bridge_core::error_code`.
        code: String,
    },
    /// Ứng dụng tắt khi câu này chưa thành chữ.
    Interrupted,
    /// Chữ có sẵn trong ô nhập của trang chat, giữ lại trước khi dọn ô đó.
    Draft { text: String, host: String },
}

impl HistoryEntry {
    pub fn text(&self) -> Option<&str> {
        match &self.content {
            EntryContent::Spoken { text, .. } | EntryContent::Draft { text, .. } => Some(text),
            EntryContent::Failed { .. } | EntryContent::Interrupted => None,
        }
    }
}

/// Phần giao diện cần biết mà không phải hỏi: có đang lưu không, và danh sách đã đổi chưa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryState {
    pub keep: KeepHistory,
    /// Lần ghi gần nhất không được: đĩa đầy, không có quyền, tệp hỏng.
    pub failing: bool,
    /// Đổi khi danh sách đổi.
    pub revision: u64,
}

/// Kết quả của một câu, để ghi vào kho.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Spoken {
        text: String,
        host: String,
        maybe_incomplete: bool,
    },
    Failed {
        code: ErrorCode,
    },
}

enum Job {
    Begin(EntryId, SystemTime),
    Audio(EntryId, Box<Frame>),
    EndAudio(EntryId),
    Restore(EntryId, SystemTime, Vec<Frame>),
    Finish(EntryId, SystemTime, Outcome, oneshot::Sender<bool>),
    Discard(EntryId),
    Draft(EntryId, SystemTime, String, String),
    Page(Option<EntryId>, Answer<HistoryPage>),
    Load(EntryId, Answer<(SystemTime, Recording)>),
    Keep(KeepHistory),
    /// Mọi việc gửi trước đó đã xong.
    Flush(oneshot::Sender<()>),
}

type Answer<T> = oneshot::Sender<Result<T, StoreError>>;

/// Đầu gửi việc.
pub struct History {
    /// `None`: không được giao kho nào.
    jobs: Option<Sender<Job>>,
    state: watch::Receiver<Option<HistoryState>>,
    interrupted: watch::Receiver<Option<EntryId>>,
}

impl History {
    /// `keep` là `None`: không được giao kho nào, nên không đụng tới đĩa.
    pub fn start(dir: PathBuf, keep: Option<KeepHistory>) -> Self {
        let shown = keep.map(|keep| HistoryState {
            keep,
            failing: false,
            revision: 0,
        });
        let (state, states) = watch::channel(shown);
        let (interrupted, found) = watch::channel(None);
        let (jobs, inbox) = channel();
        let started = keep.is_some_and(|keep| {
            let worker = Worker {
                dir,
                keep,
                store: None,
                state,
            };
            thread::Builder::new()
                .name("history".into())
                .spawn(move || worker.run(&inbox, &interrupted))
                .inspect_err(|e| log::error!("không mở được thread lịch sử: {e}"))
                .is_ok()
        });
        Self {
            jobs: started.then_some(jobs),
            state: states,
            interrupted: found,
        }
    }

    fn send(&self, job: Job) {
        if let Some(jobs) = &self.jobs {
            let _ = jobs.send(job); // thread chỉ dừng khi hỏng, và lúc đó đã ghi nhật ký
        }
    }

    /// Đổi thời hạn giữ. Chọn không lưu gì là xóa ngay mọi thứ đã lưu.
    pub fn set_keep(&self, keep: KeepHistory) {
        self.send(Job::Keep(keep));
    }

    pub fn begin(&self, id: EntryId, at: SystemTime) {
        self.send(Job::Begin(id, at));
    }

    pub fn audio(&self, id: EntryId, frame: &Frame) {
        if self.jobs.is_some() {
            self.send(Job::Audio(id, Box::new(*frame)));
        }
    }

    pub fn end_audio(&self, id: EntryId) {
        self.send(Job::EndAudio(id));
    }

    pub fn restore(&self, id: EntryId, at: SystemTime, frames: &[Frame]) {
        if self.jobs.is_some() {
            self.send(Job::Restore(id, at, frames.to_vec()));
        }
    }

    pub fn discard(&self, id: EntryId) {
        self.send(Job::Discard(id));
    }

    pub fn draft(&self, id: EntryId, at: SystemTime, host: &str, text: &str) {
        self.send(Job::Draft(id, at, host.to_owned(), text.to_owned()));
    }

    /// `false`: đáng lẽ phải lưu mà không lưu được.
    pub async fn finish(&self, id: EntryId, at: SystemTime, outcome: Outcome) -> bool {
        if self.jobs.is_none() {
            return true; // không ai nhờ lưu
        }
        let (done, saved) = oneshot::channel();
        self.send(Job::Finish(id, at, outcome, done));
        saved.await.unwrap_or(false)
    }

    pub async fn page(&self, before: Option<EntryId>) -> Result<HistoryPage, Fail> {
        self.ask(|answer| Job::Page(before, answer)).await
    }

    pub async fn load(&self, id: EntryId) -> Result<(SystemTime, Recording), Fail> {
        self.ask(|answer| Job::Load(id, answer)).await
    }

    async fn ask<T>(&self, job: impl FnOnce(Answer<T>) -> Job) -> Result<T, Fail> {
        let unavailable = || Fail::new(ErrorCode::HistoryUnavailable, "không có lịch sử");
        if self.jobs.is_none() {
            return Err(unavailable());
        }
        let (answer, reply) = oneshot::channel();
        self.send(job(answer));
        let reply = reply.await.map_err(|_| unavailable())?;
        reply.map_err(|e| Fail::new(e.code(), e.to_string()))
    }

    /// Câu lần chạy trước bỏ dở. Xong khi có câu như vậy; không có thì đợi mãi.
    pub async fn interrupted(&self) -> EntryId {
        let mut found = self.interrupted.clone();
        if let Ok(id) = found.wait_for(Option::is_some).await
            && let Some(id) = *id
        {
            return id;
        }
        std::future::pending().await
    }

    pub fn state(&self) -> Option<HistoryState> {
        self.state.borrow().clone()
    }

    pub fn watch(&self) -> watch::Receiver<Option<HistoryState>> {
        self.state.clone()
    }

    /// Ghi nốt những gì đang chờ. Gọi khi sắp tắt.
    pub async fn flush(&self) {
        let (done, flushed) = oneshot::channel();
        self.send(Job::Flush(done));
        if self.jobs.is_some() && timeout(LAST_WRITES, flushed).await.is_err() {
            log::warn!("đĩa quá chậm, chưa ghi xong lịch sử");
        }
    }
}

struct Worker {
    dir: PathBuf,
    keep: KeepHistory,
    /// Chưa mở được thì mỗi câu mới lại thử một lần: đĩa có thể đã có chỗ trở lại.
    store: Option<Store>,
    state: watch::Sender<Option<HistoryState>>,
}

impl Worker {
    fn run(mut self, jobs: &Receiver<Job>, interrupted: &watch::Sender<Option<EntryId>>) {
        if self.keep == KeepHistory::Nothing {
            self.erase();
        } else {
            match self.with(Store::recover) {
                Ok(Some(id)) => {
                    interrupted.send_replace(Some(id));
                    self.changed();
                }
                Ok(None) => {}
                Err(e) => self.failed("mở", &e),
            }
            self.purge();
        }
        let mut purged = Instant::now();
        loop {
            match jobs.recv_timeout(PURGE_EVERY.saturating_sub(purged.elapsed())) {
                Ok(job) => self.work(job),
                Err(RecvTimeoutError::Timeout) => {
                    self.purge();
                    purged = Instant::now();
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn work(&mut self, job: Job) {
        match job {
            Job::Keep(keep) => self.set_keep(keep),
            _ if self.keep == KeepHistory::Nothing => refuse(job),
            Job::Begin(id, at) => {
                if let Err(e) = self.with(|s| s.begin(id, at)) {
                    self.failed("ghi", &e);
                }
            }
            Job::Audio(id, frame) => {
                // Kho chưa mở được thì `begin` đã báo rồi.
                if let Some(Err(e)) = self.store.as_mut().map(|s| s.audio(id, &frame)) {
                    self.failed("ghi âm thanh vào", &e);
                }
            }
            Job::EndAudio(id) => {
                if let Some(store) = &mut self.store {
                    store.end_audio(id);
                }
            }
            Job::Restore(id, at, frames) => {
                if let Err(e) = self.with(|s| s.restore(id, at, &frames)) {
                    self.failed("ghi", &e);
                }
            }
            Job::Finish(id, at, outcome, done) => {
                let saved = self.with(|s| s.finish(id, at, &outcome));
                match &saved {
                    Ok(()) => self.succeeded(),
                    Err(e) => self.failed("ghi", e),
                }
                let _ = done.send(saved.is_ok()); // bên hỏi có thể đã bỏ đi
            }
            Job::Discard(id) => {
                if let Err(e) = self.with(|s| s.discard(id)) {
                    self.failed("xóa một câu khỏi", &e);
                }
            }
            Job::Draft(id, at, host, text) => match self.with(|s| s.draft(id, at, &host, &text)) {
                Ok(()) => {
                    log::info!("ô nhập của {host} có sẵn chữ, đã giữ lại trong lịch sử");
                    self.succeeded();
                }
                Err(e) => self.failed("giữ bản nháp trong", &e),
            },
            Job::Page(before, answer) => {
                let _ = answer.send(self.with(|s| s.page(before)));
            }
            Job::Load(id, answer) => {
                let _ = answer.send(self.with(|s| s.load(id)));
            }
            Job::Flush(done) => {
                let _ = done.send(());
            }
        }
    }

    fn set_keep(&mut self, keep: KeepHistory) {
        self.keep = keep;
        self.state.send_modify(|state| {
            if let Some(state) = state {
                state.keep = keep;
                state.failing = false;
                state.revision += 1;
            }
        });
        if keep == KeepHistory::Nothing {
            self.erase();
        } else {
            if let Some(store) = &mut self.store {
                store.set_keep(keep);
            }
            self.purge();
        }
    }

    fn erase(&mut self) {
        self.store = None; // Windows không cho xóa tệp đang mở
        if let Err(e) = store::erase(&self.dir) {
            self.failed("xóa hết", &e.into());
        }
    }

    fn with<T>(
        &mut self,
        work: impl FnOnce(&mut Store) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        let store = match &mut self.store {
            Some(store) => store,
            none => none.insert(Store::open(&self.dir, self.keep)?),
        };
        work(store)
    }

    fn purge(&mut self) {
        if self.keep == KeepHistory::Nothing {
            return;
        }
        match self.with(|s| s.purge(SystemTime::now())) {
            Ok(true) => self.changed(),
            Ok(false) => {}
            Err(e) => self.failed("dọn", &e),
        }
    }

    fn changed(&self) {
        self.state.send_modify(|state| {
            if let Some(state) = state {
                state.revision += 1;
            }
        });
    }

    fn succeeded(&self) {
        self.state.send_modify(|state| {
            if let Some(state) = state {
                state.revision += 1;
                state.failing = false;
            }
        });
    }

    /// Câu chữ của lỗi SQLite có thể kèm lệnh SQL, nhưng không bao giờ kèm giá trị: giá trị luôn đi riêng.
    fn failed(&self, doing: &str, e: &StoreError) {
        log::warn!("không {doing} lịch sử được: {e}");
        self.state.send_if_modified(|state| {
            let state = state.as_mut().filter(|state| !state.failing);
            state.map(|state| state.failing = true).is_some()
        });
    }
}

/// Đang không lưu gì. Câu vẫn ra chữ, nên không phải là lỗi.
fn refuse(job: Job) {
    // Bên hỏi có thể đã bỏ đi, nên không cần biết có gửi được không.
    match job {
        Job::Finish(.., done) => drop(done.send(true)),
        Job::Page(_, answer) => drop(answer.send(Err(StoreError::Off))),
        Job::Load(_, answer) => drop(answer.send(Err(StoreError::Off))),
        Job::Flush(done) => drop(done.send(())),
        Job::Draft(_, _, host, _) => {
            log::warn!("ô nhập của {host} có sẵn chữ; không giữ lại vì lịch sử đang tắt");
        }
        Job::Begin(..)
        | Job::Audio(..)
        | Job::EndAudio(_)
        | Job::Restore(..)
        | Job::Discard(_)
        | Job::Keep(_) => {}
    }
}

/// Nơi để lịch sử: cạnh số đo, nên bài thử đặt chỗ khác cho số đo thì lịch sử cũng theo.
pub fn beside_stats(stats: &Path) -> PathBuf {
    stats.with_file_name("history")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    /// Giao diện đọc cùng tệp này.
    #[test]
    fn the_shared_history_sample_is_exactly_what_we_send() {
        let sample = include_str!("../../../../tests/contract/history-page.json");
        let sample: Value = serde_json::from_str(sample).unwrap();
        let page: HistoryPage = serde_json::from_value(sample.clone()).unwrap();
        assert_eq!(serde_json::to_value(&page).unwrap(), sample);
        for entry in &page.entries {
            if let EntryContent::Failed { code } = &entry.content {
                assert!(ErrorCode::parse(code).is_some());
            }
        }
    }

    /// Bài thử và lệnh `vbctl` cũng dựng engine; chúng không được đụng tới lịch sử thật.
    #[tokio::test]
    async fn without_a_choice_from_the_user_the_disk_is_not_touched() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("history");
        std::fs::create_dir(&home).unwrap();
        std::fs::write(home.join("history.db"), "của người khác").unwrap();
        let history = History::start(home.clone(), None);
        history.begin(1, SystemTime::now());
        assert!(history.page(None).await.is_err());
        history.flush().await;
        let left = std::fs::read_to_string(home.join("history.db")).unwrap();
        assert_eq!(left, "của người khác");
        assert_eq!(std::fs::read_dir(&home).unwrap().count(), 1);
    }
}
