//! Cả đường đi của một câu, với phím, màn hình, micro và trang chat giả: nhấn phím thì chữ tới đâu, và micro có đóng không.

mod opening;

use super::*;
use crate::chat_pages::{Page, host_in};
use crate::config::Config;
use crate::desktop::{ChatWindow, ChatWindows, DesktopError, Result as Done};
use crate::history::{EntryContent, HistoryEntry};
use crate::mic::Microphone;
use crate::mic::fake::{Sound, asked_for, open_now, play};
use crate::settings::KeepHistory;
use crate::state::{EngineState, Outcome, SourceStatus};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Mutex as SyncMutex;
use tokio::sync::watch;
use tokio::task::LocalSet;
use tokio::time::timeout;
use voice_bridge_core::shortcut::Shortcut;

const SAID: &str = "xin chào";
/// Trang thật mất vài trăm ms mới ra chữ.
const PAGE_THINKS: Duration = Duration::from_millis(80);

#[derive(Default)]
struct Desk {
    window: SyncMutex<Option<WindowId>>,
    locked: SyncMutex<bool>,
    /// Không có ô nào nhận chữ.
    nobody_reads: SyncMutex<bool>,
    pasted: SyncMutex<Vec<String>>,
    copied: SyncMutex<Vec<String>>,
    tell: SyncMutex<Option<Tell>>,
    /// Các phím đang bị giữ cho ta.
    watched: Arc<SyncMutex<Vec<String>>>,
    cancel_key_held: Arc<SyncMutex<bool>>,
}

impl UserDesktop for Desk {
    fn active_window(&self) -> Option<WindowId> {
        self.window.lock().unwrap().clone()
    }
    fn locked(&self) -> bool {
        *self.locked.lock().unwrap()
    }
    fn paste(&self, text: &str) -> Done<bool> {
        if *self.nobody_reads.lock().unwrap() {
            return Ok(false);
        }
        self.pasted.lock().unwrap().push(text.into());
        Ok(true)
    }
    fn copy(&self, text: &str) -> Done<()> {
        self.copied.lock().unwrap().push(text.into());
        Ok(())
    }
    fn watch_keys(&self, talk: &Shortcut, tell: &Tell) -> Done<Box<dyn KeyWatch>> {
        tell(UserEvent::KeyStatus(KeyStatus::Ready));
        *self.tell.lock().unwrap() = Some(Arc::clone(tell));
        self.watched.lock().unwrap().push(talk.to_string());
        Ok(Box::new(HeldKeys {
            cancel: Arc::clone(&self.cancel_key_held),
            talk: talk.to_string(),
            watched: Arc::clone(&self.watched),
        }))
    }
    fn notify(&self, _: &str, _: &str, _: u32) -> Done<()> {
        Ok(())
    }
    fn dismiss_notification(&self) -> Done<()> {
        Ok(())
    }
}

struct HeldKeys {
    cancel: Arc<SyncMutex<bool>>,
    talk: String,
    watched: Arc<SyncMutex<Vec<String>>>,
}

impl KeyWatch for HeldKeys {
    fn hold_cancel_key(&self, hold: bool) {
        *self.cancel.lock().unwrap() = hold;
    }
}

impl Drop for HeldKeys {
    fn drop(&mut self) {
        std::thread::sleep(Duration::from_millis(30)); // trả phím lại cho hệ thống cũng mất thời gian
        self.watched.lock().unwrap().retain(|k| *k != self.talk);
    }
}

/// Cửa sổ chat giả. Mã của mỗi cửa sổ là tên miền của trang trong đó.
#[derive(Default)]
struct Windows {
    /// Mọi việc đã làm với cửa sổ, theo thứ tự.
    log: SyncMutex<Vec<String>>,
    alive: SyncMutex<Vec<WindowId>>,
    /// Trình duyệt không mở được.
    broken: SyncMutex<bool>,
}

impl Windows {
    fn note(&self, what: String) -> Done<()> {
        self.log.lock().unwrap().push(what);
        Ok(())
    }

    fn log(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }

    fn vanish(&self, window: &str) {
        self.alive.lock().unwrap().retain(|w| w != window);
    }
}

impl ChatWindows for Windows {
    fn press_key(&self, _: &WindowId, _: &str) -> Done<()> {
        Ok(())
    }
    fn open_chat(&self, chat: &ChatWindow<'_>) -> Done<WindowId> {
        if *self.broken.lock().unwrap() {
            return Err(DesktopError::Refused("không mở được".into()));
        }
        let host = host_in(chat.url).to_owned();
        let how = if chat.hidden { "ngầm" } else { "hiện ra" };
        self.note(format!("mở {host} ({}) {how}", chat.profile))?;
        self.alive.lock().unwrap().push(host.clone());
        Ok(host)
    }
    fn hide_chat(&self, window: &WindowId, _: bool) -> Done<()> {
        self.note(format!("ẩn {window}"))
    }
    fn show_chat(&self, window: &WindowId) -> Done<()> {
        self.note(format!("hiện {window}"))
    }
    fn is_open(&self, window: &WindowId) -> bool {
        self.alive.lock().unwrap().contains(window)
    }
    fn close_chat(&self, window: &WindowId) -> Done<()> {
        self.vanish(window);
        self.note(format!("đóng {window}"))
    }
    fn release_hidden(&self) -> Done<()> {
        Ok(())
    }
}

enum Place {
    Pasted,
    Copied,
}

struct Bench {
    desk: Arc<Desk>,
    dictation: Rc<Dictation>,
    states: watch::Receiver<EngineState>,
    /// Trang trả lỗi thay vì chữ.
    page_fails: Rc<Cell<bool>>,
    windows: Arc<Windows>,
    /// Nơi để dữ liệu của engine này.
    data: PathBuf,
}

/// Extension báo đang có trang nào.
fn page_tabs(host: &str, token: &str) -> Value {
    json!({"type": "tabs", "tabs": [{"host": host, "token": token}], "version": "1", "protocol": 3})
}

/// Extension báo tình trạng của một trang.
fn page_info(host: &str, token: &str, ready: bool) -> Value {
    let start = ready.then_some("mic");
    json!({"type": "info", "host": host, "tab": token, "ready": ready, "active": true, "start": start, "mic": false, "visible": true})
}

/// Trang chat giả: mở micro ngay, hết tiếng thì trả chữ.
fn chat_page(engine: &Rc<Engine>, host: &str) -> Rc<Cell<bool>> {
    let fails = Rc::new(Cell::new(false));
    let (to_page, mut inbox) = unbounded_channel::<String>();
    let conn = engine.connected(to_page);
    let (engine, failing) = (Rc::clone(engine), Rc::clone(&fails));
    let (host, token) = (host.to_owned(), engine.pair(host));
    let (tabs, ready) = (page_tabs(&host, &token), page_info(&host, &token, true));
    let answer = move |mut m: Value| {
        m["host"] = json!(host); // extension gắn tên trang và mã vào mọi tin
        m["tab"] = json!(token);
        engine.on_message(conn, crate::turn::object(m));
    };
    answer(tabs);
    answer(ready);
    spawn_local(async move {
        let mut ended = Value::Null;
        while let Some(m) = inbox.recv().await {
            let m: Value = serde_json::from_str(&m).unwrap();
            let id = &m["id"];
            if m["type"] == "begin" {
                answer(json!({"type": "mic", "id": id, "open": true}));
            }
            if m["type"] == "pcm" {
                answer(
                    json!({"type": "pos", "id": id, "i": m["n"], "gaps": 0, "lead": 40, "want": 60}),
                );
            }
            if m["type"] != "tick" || m["want"] == "run" || ended == *id {
                continue;
            }
            ended = id.clone();
            sleep(PAGE_THINKS).await;
            if m["want"] == "end" && failing.get() {
                answer(
                    json!({"type": "error", "id": id, "code": "PAGE_NOT_READY", "error": "hỏng", "retry": false}),
                );
            } else if m["want"] == "end" {
                answer(json!({"type": "result", "id": id, "text": SAID}));
            }
            answer(json!({"type": "clean", "id": id, "clean": true}));
        }
    });
    fails
}

/// Chạy một bài thử với mọi thứ đã sẵn sàng. Bài thử nào xong cũng phải để micro đóng.
async fn on_bench(test: impl AsyncFnOnce(&mut Bench)) {
    let dir = tempfile::tempdir().unwrap();
    on_bench_with(dir.path(), KeepHistory::FourteenDays, test).await;
}

async fn on_bench_with(data: &Path, keep: KeepHistory, test: impl AsyncFnOnce(&mut Bench)) {
    let with_a_page = async |b: &mut Bench| {
        b.page_fails = chat_page(&b.engine(), "x");
        test(b).await;
    };
    on_bare_bench(data, |c| c.keep_history = Some(keep), with_a_page).await;
}

/// Chưa có trang chat nào mở.
async fn on_bare_bench(
    data: &Path,
    change: impl FnOnce(&mut Config),
    test: impl AsyncFnOnce(&mut Bench),
) {
    let mut config = Config {
        endpoint: data.join("s"),
        stats: data.join("stats"),
        keep_history: Some(KeepHistory::FourteenDays),
        extension_dir: None::<PathBuf>,
        trail_ms: Some(0),
        talk_key: Some("F9".parse().unwrap()),
        ..Config::from_env()
    };
    change(&mut config);
    play(Sound::Speech);
    let run = async {
        let windows = Arc::new(Windows::default());
        let engine = Rc::new(Engine::new(config, Arc::<Windows>::clone(&windows)));
        let states = engine.watch();
        let reporter = Rc::clone(&engine);
        spawn_local(async move { reporter.report_changes().await });
        let desk = Arc::new(Desk::default());
        *desk.window.lock().unwrap() = Some("soạn thảo".into());
        let user: Arc<dyn UserDesktop> = Arc::<Desk>::clone(&desk);
        let mut bench = Bench {
            dictation: Dictation::start(&engine, user),
            desk,
            states,
            page_fails: Rc::default(),
            windows,
            data: data.to_owned(),
        };
        bench
            .until(|s| {
                s.talk_key
                    .as_ref()
                    .is_some_and(|k| k.status == KeyStatus::Ready)
            })
            .await;
        while bench.desk.tell.lock().unwrap().is_none() {
            sleep(Duration::from_millis(5)).await;
        }
        test(&mut bench).await;
        bench.microphone_closes().await;
    };
    LocalSet::new().run_until(run).await;
}

impl Bench {
    fn tell(&self, event: UserEvent) {
        let tell = self.desk.tell.lock().unwrap().clone().unwrap();
        tell(event);
    }

    fn press(&self) {
        self.tell(UserEvent::Press { at: Instant::now() });
    }

    fn release(&self) {
        self.tell(UserEvent::Release { at: Instant::now() });
    }

    fn engine(&self) -> Rc<Engine> {
        Rc::clone(&self.dictation.engine)
    }

    async fn history(&self) -> Vec<HistoryEntry> {
        self.engine().history.page(None).await.unwrap().entries
    }

    /// Nội dung mọi tệp engine để lại trên đĩa.
    fn on_disk(&self) -> Vec<u8> {
        fn read(path: &Path, into: &mut Vec<u8>) {
            for entry in std::fs::read_dir(path).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    read(&path, into);
                } else if path.is_file() {
                    into.extend(std::fs::read(path).unwrap());
                }
            }
        }
        let mut bytes = Vec::new();
        read(&self.data, &mut bytes);
        bytes
    }

    async fn until(&mut self, wanted: impl Fn(&EngineState) -> bool) -> EngineState {
        let found = timeout(Duration::from_secs(8), self.states.wait_for(wanted)).await;
        found.expect("chờ quá 8 giây").unwrap().clone()
    }

    async fn overlay(&mut self, wanted: Overlay) {
        self.until(|s| s.overlay == wanted).await;
    }

    fn shown(&self) -> Overlay {
        self.states.borrow().overlay.clone()
    }

    async fn microphone_closes(&mut self) {
        let end = Instant::now() + Duration::from_secs(1);
        while open_now() > 0 {
            assert!(Instant::now() < end, "micro còn mở");
            sleep(Duration::from_millis(10)).await;
        }
    }

    /// Giữ phím nói chừng nửa giây.
    async fn speak(&mut self) {
        self.press();
        self.overlay(LISTENING).await;
        ms(450).await;
        self.release();
    }

    /// Chữ vào đúng một chỗ, đúng một lần.
    async fn words_were(&self, place: Place) {
        let end = Instant::now() + Duration::from_secs(8);
        while self.pasted().len() + self.copied().len() == 0 {
            assert!(Instant::now() < end, "chữ không tới đâu cả");
            ms(5).await;
        }
        ms(30).await;
        let typed = vec![format!("{SAID}{}", config::suffix())];
        let expected = match place {
            Place::Pasted => (typed, vec![]),
            Place::Copied => (vec![], typed),
        };
        assert_eq!((self.pasted(), self.copied()), expected);
    }

    fn pasted(&self) -> Vec<String> {
        self.desk.pasted.lock().unwrap().clone()
    }

    fn copied(&self) -> Vec<String> {
        self.desk.copied.lock().unwrap().clone()
    }
}

const LISTENING: Overlay = Overlay::Listening { hands_free: false };
const HANDS_FREE: Overlay = Overlay::Listening { hands_free: true };

async fn ms(n: u64) {
    sleep(Duration::from_millis(n)).await;
}

fn notice(notice: Notice) -> Overlay {
    Overlay::Notice { notice }
}

#[tokio::test]
async fn hold_speak_release_puts_the_words_in_the_window() {
    on_bench(async |b| {
        b.press();
        b.overlay(LISTENING).await;
        assert!(
            *b.desk.cancel_key_held.lock().unwrap(),
            "đang nghe thì Esc là hủy"
        );
        let heard = b.until(|s| s.recording.as_ref().is_some_and(|r| r.level > 0.0));
        heard.await; // sóng âm nhảy khi có tiếng
        ms(400).await;
        b.release();
        b.overlay(Overlay::Processing).await;
        assert!(
            !*b.desk.cancel_key_held.lock().unwrap(),
            "hết nghe thì trả lại Esc"
        );
        b.overlay(Overlay::Hidden).await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

#[tokio::test]
async fn a_tap_opens_nothing_and_reminds_a_few_times() {
    on_bench(async |b| {
        for n in 0..HINTS + 1 {
            b.press();
            b.release();
            b.overlay(LISTENING).await;
            if n < HINTS {
                b.overlay(notice(Notice::HoldToTalk)).await;
            } else {
                b.overlay(Overlay::Hidden).await;
            }
            b.microphone_closes().await;
            let state = b.until(|_| true).await;
            assert_eq!(state.processing, None, "không ai chờ chữ của lượt đã bỏ");
        }
        assert!(b.pasted().is_empty() && b.copied().is_empty());
    })
    .await;
}

/// Mở ứng dụng mỗi ngày thì không ai muốn bị nhắc lại mãi.
#[tokio::test]
async fn the_reminder_is_not_repeated_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    for run in 0..HINTS + 1 {
        on_bench_with(dir.path(), KeepHistory::FourteenDays, async |b| {
            b.press();
            b.release();
            b.overlay(LISTENING).await;
            let hinted = run < HINTS;
            b.overlay(if hinted {
                notice(Notice::HoldToTalk)
            } else {
                Overlay::Hidden
            })
            .await;
            b.microphone_closes().await;
        })
        .await;
    }
}

#[tokio::test]
async fn two_taps_listen_until_the_next_one() {
    on_bench(async |b| {
        for _ in 0..2 {
            b.press();
            ms(80).await;
            b.release();
            ms(80).await;
        }
        b.overlay(HANDS_FREE).await;
        ms(700).await;
        assert_eq!(open_now(), 1, "không giữ phím mà vẫn nghe");
        b.press();
        b.release();
        b.overlay(Overlay::Hidden).await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

#[tokio::test]
async fn words_never_go_to_a_window_the_user_moved_to() {
    on_bench(async |b| {
        b.speak().await;
        b.overlay(Overlay::Processing).await;
        ms(20).await;
        *b.desk.window.lock().unwrap() = Some("chat với sếp".into());
        b.overlay(notice(Notice::Copied)).await;
        b.words_were(Place::Copied).await;
    })
    .await;
}

#[tokio::test]
async fn words_nobody_took_stay_in_the_clipboard() {
    on_bench(async |b| {
        *b.desk.nobody_reads.lock().unwrap() = true;
        b.speak().await;
        b.overlay(notice(Notice::Copied)).await;
        b.words_were(Place::Copied).await;
    })
    .await;
}

/// L-21. Nói rảnh tay rồi khóa máy đi chỗ khác: micro không được mở tiếp.
#[tokio::test]
async fn locking_the_screen_closes_the_microphone_and_pastes_nothing() {
    on_bench(async |b| {
        b.dictation.command(Command::Toggle);
        b.overlay(HANDS_FREE).await;
        ms(300).await;
        *b.desk.locked.lock().unwrap() = true;
        b.until(|s| s.recording.is_none()).await;
        b.microphone_closes().await;
        b.overlay(notice(Notice::Copied)).await;
        // Không dán vào đâu cả, nhưng câu đang nói không mất.
        b.words_were(Place::Copied).await;
        ms(5500).await;
        let still = b.until(|_| true).await.overlay;
        assert_eq!(
            still,
            notice(Notice::Copied),
            "đang khóa thì chưa ai thấy lời nhắn"
        );
        // Đang khóa mà phím vẫn tới: đóng ngay.
        b.press();
        b.microphone_closes().await;
    })
    .await;
}

/// Mất nguồn phím, hoặc máy sắp ngủ: lần nhả sẽ không bao giờ tới.
#[tokio::test]
async fn losing_the_keyboard_ends_the_turn_and_keeps_the_words() {
    on_bench(async |b| {
        b.press();
        b.overlay(LISTENING).await;
        ms(450).await;
        b.tell(UserEvent::KeyStatus(KeyStatus::Lost));
        b.tell(UserEvent::Interrupted);
        b.overlay(Overlay::Hidden).await;
        b.words_were(Place::Pasted).await;
        let state = b.until(|_| true).await;
        assert_eq!(state.talk_key.unwrap().status, KeyStatus::Lost);
    })
    .await;
}

#[tokio::test]
async fn a_cancelled_sentence_can_be_taken_back() {
    on_bench(async |b| {
        b.press();
        b.overlay(LISTENING).await;
        ms(450).await;
        b.tell(UserEvent::Cancel { at: Instant::now() });
        b.overlay(Overlay::Cancelled).await;
        b.microphone_closes().await;
        b.release();
        ms(300).await;
        assert!(b.pasted().is_empty() && b.copied().is_empty());
        b.dictation.command(Command::Again);
        b.overlay(Overlay::Hidden).await;
        b.words_were(Place::Pasted).await;
        b.dictation.command(Command::Again); // lấy lại rồi thì thôi
        ms(200).await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

#[tokio::test]
async fn a_failed_sentence_can_be_tried_again_without_speaking() {
    on_bench(async |b| {
        b.page_fails.set(true);
        b.speak().await;
        let failed = Overlay::Failed {
            code: "PAGE_NOT_READY".into(),
            can_retry: true,
        };
        b.overlay(failed.clone()).await;
        b.dictation.command(Command::Again);
        b.overlay(Overlay::Processing).await;
        b.overlay(failed).await; // vẫn hỏng thì vẫn còn thử lại được
        b.page_fails.set(false);
        b.dictation.command(Command::Again);
        b.overlay(Overlay::Hidden).await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

#[tokio::test]
async fn silence_is_not_an_error() {
    on_bench(async |b| {
        play(Sound::Silence);
        b.speak().await;
        let state = b.until(|s| s.last_turn.is_some()).await;
        let no_speech = Outcome::Failed {
            code: "NO_SPEECH".into(),
        };
        assert_eq!(state.last_turn.unwrap().outcome, no_speech);
        b.overlay(Overlay::Hidden).await;
        assert!(b.pasted().is_empty() && b.copied().is_empty());
    })
    .await;
}

#[tokio::test]
async fn a_missing_microphone_is_said_and_the_next_press_works() {
    on_bench(async |b| {
        play(Sound::Missing);
        b.press();
        let failed = Overlay::Failed {
            code: "NO_MICROPHONE".into(),
            can_retry: false,
        };
        b.overlay(failed).await;
        b.release();
        play(Sound::Speech);
        ms(100).await;
        b.speak().await;
        b.overlay(Overlay::Processing).await;
        b.overlay(Overlay::Hidden).await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

#[tokio::test]
async fn a_microphone_pulled_out_mid_sentence_keeps_what_was_said() {
    on_bench(async |b| {
        b.press();
        b.overlay(LISTENING).await;
        ms(500).await;
        play(Sound::Unplugged);
        b.overlay(Overlay::Hidden).await;
        b.words_were(Place::Pasted).await;
        play(Sound::Speech);
        b.release();
        ms(200).await;
        assert_eq!(open_now(), 0, "nhả phím sau đó không mở lại gì");
    })
    .await;
}

/// `vbctl` bản cũ mở micro bằng lệnh `start`: nút trên khung nổi vẫn phải dừng được nó.
#[tokio::test]
async fn the_buttons_also_work_on_a_turn_started_elsewhere() {
    on_bench(async |b| {
        let start = json!({"op": "start"});
        b.dictation
            .engine
            .command(crate::turn::object(start))
            .await
            .unwrap();
        b.overlay(LISTENING).await;
        ms(450).await;
        b.dictation.command(Command::Finish);
        b.overlay(Overlay::Hidden).await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

#[test]
fn every_command_has_one_name() {
    for (name, command) in Command::ALL {
        assert_eq!(Command::parse(name), Some(command));
        assert_eq!(command.name(), name);
    }
    assert_eq!(Command::parse("quit"), None);
}

// ---------- lịch sử ----------

fn said() -> EntryContent {
    EntryContent::Spoken {
        text: SAID.into(),
        host: "x".into(),
        maybe_incomplete: false,
    }
}

#[tokio::test]
async fn every_sentence_is_kept_and_nothing_else() {
    on_bench(async |b| {
        b.press(); // chạm nhầm
        b.release();
        b.overlay(notice(Notice::HoldToTalk)).await;
        b.overlay(Overlay::Hidden).await;
        play(Sound::Silence);
        b.speak().await;
        b.until(|s| s.last_turn.is_some()).await;
        play(Sound::Speech);
        b.speak().await;
        b.words_were(Place::Pasted).await;
        let state = b.until(|s| s.history.as_ref().is_some_and(|h| h.revision > 0));
        assert!(!state.await.history.unwrap().failing);
        let kept = b.history().await;
        assert_eq!(kept.len(), 1, "{kept:?}");
        assert_eq!(kept[0].content, said());
        assert!(kept[0].audio_seconds.is_some_and(|s| s > 0.4));
        let left = b.data.join("history/audio");
        assert_eq!(std::fs::read_dir(left).unwrap().count(), 1);
    })
    .await;
}

#[tokio::test]
async fn a_cancelled_sentence_is_kept_only_when_taken_back() {
    on_bench(async |b| {
        b.press();
        b.overlay(LISTENING).await;
        ms(450).await;
        b.tell(UserEvent::Cancel { at: Instant::now() });
        b.overlay(Overlay::Cancelled).await;
        b.microphone_closes().await;
        ms(50).await;
        assert!(b.history().await.is_empty());
        b.dictation.command(Command::Again);
        b.words_were(Place::Pasted).await;
        let kept = b.history().await;
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].content, said());
        assert!(kept[0].audio_seconds.is_some());
    })
    .await;
}

#[tokio::test]
async fn a_failed_sentence_is_one_entry_however_often_it_is_retried() {
    on_bench(async |b| {
        b.page_fails.set(true);
        b.speak().await;
        let failed = Overlay::Failed {
            code: "PAGE_NOT_READY".into(),
            can_retry: true,
        };
        b.overlay(failed.clone()).await;
        b.dictation.command(Command::Again);
        b.overlay(Overlay::Processing).await;
        b.overlay(failed).await;
        ms(30).await;
        let kept = b.history().await;
        assert_eq!(kept.len(), 1);
        let code = "PAGE_NOT_READY".into();
        assert_eq!(kept[0].content, EntryContent::Failed { code });

        // Thử lại từ màn hình lịch sử: có chữ để sao chép, không dán vào cửa sổ đang mở.
        b.page_fails.set(false);
        let retry = |id: u64| crate::turn::object(json!({"op": "retryEntry", "entry": id}));
        let engine = b.engine();
        let (first, second) = tokio::join!(
            engine.command(retry(kept[0].id)),
            engine.command(retry(kept[0].id))
        );
        let texts = [first, second].map(|r| r.map(|r| r["text"].clone()).map_err(|e| e.code));
        assert!(texts.contains(&Ok(json!(SAID))), "{texts:?}");
        assert!(texts.contains(&Err(ErrorCode::Busy)), "{texts:?}");
        ms(30).await;
        assert_eq!(b.history().await[0].content, said());
        assert!(b.pasted().is_empty() && b.copied().is_empty());
        let gone = engine.command(retry(1)).await.unwrap_err();
        assert_eq!(gone.code, ErrorCode::RecordingGone);
    })
    .await;
}

/// L-02. Ứng dụng bị giết khi người dùng đang nói.
#[tokio::test]
async fn a_sentence_cut_short_by_a_crash_can_be_recovered_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    let keep = KeepHistory::FourteenDays;
    on_bench_with(dir.path(), keep, async |b| {
        b.speak().await;
        b.words_were(Place::Pasted).await;
        b.press();
        b.overlay(LISTENING).await;
        ms(600).await;
        // Đợi những gì đã thu xuống tới đĩa: câu hỏi này xếp sau các việc ghi và không có hạn giờ, còn `flush` chỉ đợi một giây, máy
        // của CI ghi chậm hơn thế thì bản chụp thiếu câu (L-S7-02).
        b.history().await;
        // Chụp lại đĩa đúng lúc này, như khi tiến trình bị giết.
        copy_all(
            &dir.path().join("history"),
            &dir.path().join("crash/history"),
        );
        b.release();
    })
    .await;
    on_bench_with(&dir.path().join("crash"), keep, async |b| {
        b.overlay(Overlay::Interrupted).await;
        assert_eq!(b.history().await[0].content, EntryContent::Interrupted);
        b.dictation.command(Command::Cancel); // để sau
        b.overlay(Overlay::Hidden).await;
        b.dictation.command(Command::Again);
        b.overlay(notice(Notice::Copied)).await;
        // Lúc này người dùng có thể đang ở cửa sổ khác hẳn, nên không dán.
        b.words_were(Place::Copied).await;
        let kept = b.history().await;
        assert_eq!(kept.len(), 2);
        assert!(kept.iter().all(|e| e.content == said()), "{kept:?}");
    })
    .await;
}

fn copy_all(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_all(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

#[tokio::test]
async fn keeping_nothing_leaves_no_trace_of_what_was_said() {
    let dir = tempfile::tempdir().unwrap();
    on_bench_with(dir.path(), KeepHistory::Nothing, async |b| {
        b.press();
        b.overlay(LISTENING).await;
        ms(300).await;
        assert!(
            !b.data.join("history").exists(),
            "đang nói cũng không ghi tạm"
        );
        ms(200).await;
        b.release();
        b.words_were(Place::Pasted).await;
        b.overlay(Overlay::Hidden).await; // không báo lỗi gì
        assert!(!b.data.join("history").exists());
        let disk = b.on_disk();
        assert!(!disk.is_empty(), "số đo thì vẫn ghi");
        let words = SAID.as_bytes();
        assert!(!disk.windows(words.len()).any(|w| w == words));
        let page = b.engine().history.page(None).await;
        assert_eq!(page.unwrap_err().code, ErrorCode::HistoryUnavailable);
    })
    .await;
}

#[tokio::test]
async fn when_the_history_cannot_be_written_the_words_still_arrive() {
    let dir = tempfile::tempdir().unwrap();
    let blocked = dir.path().join("history");
    std::fs::write(&blocked, "không phải thư mục").unwrap();
    on_bench_with(dir.path(), KeepHistory::FourteenDays, async |b| {
        b.speak().await;
        b.words_were(Place::Pasted).await;
        b.overlay(notice(Notice::NotSaved)).await;
        assert!(b.until(|_| true).await.history.unwrap().failing);

        std::fs::remove_file(&blocked).unwrap(); // sửa xong thì câu sau lưu được ngay
        b.speak().await;
        b.until(|s| s.history.as_ref().is_some_and(|h| !h.failing))
            .await;
        assert_eq!(b.history().await[0].content, said());
    })
    .await;
}

// ---------- đổi cài đặt lúc đang chạy ----------

fn with_key(key: &str) -> Settings {
    let mut settings = Settings::default();
    settings.talk_key = key.into();
    settings
}

fn key_is(key: &str) -> impl Fn(&EngineState) -> bool {
    move |s| {
        let ready = |k: &TalkKeyState| k.shortcut == key && k.status == KeyStatus::Ready;
        s.talk_key.as_ref().is_some_and(ready)
    }
}

#[tokio::test]
async fn a_new_talk_key_works_at_once_and_the_old_one_is_given_back() {
    on_bench(async |b| {
        let old = b.desk.tell.lock().unwrap().clone().unwrap();
        b.press();
        b.overlay(LISTENING).await;
        ms(450).await;
        // Đổi phím khi đang giữ phím cũ: micro phải đóng, câu đang nói không mất.
        b.dictation.apply(&with_key("Ctrl+Alt+Space"));
        b.until(key_is("Ctrl+Alt+Space")).await;
        b.microphone_closes().await;
        b.words_were(Place::Pasted).await;
        assert_eq!(*b.desk.watched.lock().unwrap(), ["Ctrl+Alt+Space"]);

        old(UserEvent::Press { at: Instant::now() });
        ms(100).await;
        assert_eq!(open_now(), 0, "phím cũ không còn tác dụng");
        b.desk.pasted.lock().unwrap().clear();
        b.speak().await;
        b.words_were(Place::Pasted).await;
    })
    .await;
}

#[tokio::test]
async fn a_new_microphone_is_used_from_the_next_sentence() {
    on_bench(async |b| {
        let chosen = |id: Option<&str>| {
            let mut settings = with_key("F9");
            settings.microphone = id.map(|id| Microphone {
                id: id.into(),
                name: "Micro USB".into(),
            });
            settings
        };
        b.speak().await;
        b.words_were(Place::Pasted).await;
        assert_eq!(asked_for(), None);
        for id in [Some("usb"), None] {
            b.desk.pasted.lock().unwrap().clear();
            b.dictation.apply(&chosen(id));
            b.speak().await;
            b.words_were(Place::Pasted).await;
            assert_eq!(asked_for().as_deref(), id);
        }
    })
    .await;
}

#[tokio::test]
async fn changing_the_key_many_times_ends_with_only_the_last_one() {
    on_bench(async |b| {
        for key in ["F10", "F11", "F9", "F8", "F9"] {
            b.dictation.apply(&with_key(key));
            ms(7).await;
        }
        ms(400).await;
        b.until(key_is("F9")).await;
        assert_eq!(*b.desk.watched.lock().unwrap(), ["F9"]);
    })
    .await;
}

#[tokio::test]
async fn history_can_be_turned_off_and_on_again_while_running() {
    on_bench(async |b| {
        let keep = |keep_history| {
            let mut settings = Settings::default();
            settings.keep_history = keep_history;
            settings
        };
        let kept_for =
            |wanted| move |s: &EngineState| s.history.as_ref().is_some_and(|h| h.keep == wanted);
        b.speak().await;
        b.words_were(Place::Pasted).await;
        assert_eq!(b.history().await.len(), 1);

        // Tắt ngay khi đang nói: câu này vẫn ra chữ, nhưng không còn gì trên đĩa.
        b.desk.pasted.lock().unwrap().clear();
        b.press();
        b.overlay(LISTENING).await;
        ms(300).await;
        b.dictation.apply(&keep(KeepHistory::Nothing));
        b.until(kept_for(KeepHistory::Nothing)).await;
        ms(200).await;
        b.release();
        b.words_were(Place::Pasted).await;
        ms(50).await;
        assert!(!b.data.join("history").exists());
        b.overlay(Overlay::Hidden).await;

        b.dictation.apply(&keep(KeepHistory::OneDay));
        b.until(kept_for(KeepHistory::OneDay)).await;
        b.desk.pasted.lock().unwrap().clear();
        b.speak().await;
        b.words_were(Place::Pasted).await;
        assert_eq!(b.history().await.len(), 1);
    })
    .await;
}
