//! Cả đường đi của một câu, với phím, màn hình, micro và trang chat giả: nhấn phím thì chữ tới đâu, và micro có đóng không.

use super::*;
use crate::config::Config;
use crate::desktop::{ChatWindow, ChatWindows, Result as Done};
use crate::mic::fake::{Sound, open_now, play};
use crate::state::{EngineState, Outcome};
use serde_json::json;
use std::path::PathBuf;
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
    fn watch_keys(&self, _: &Shortcut, tell: &Tell) -> Done<Box<dyn KeyWatch>> {
        tell(UserEvent::KeyStatus(KeyStatus::Ready));
        *self.tell.lock().unwrap() = Some(Arc::clone(tell));
        Ok(Box::new(HeldKeys(Arc::clone(&self.cancel_key_held))))
    }
    fn notify(&self, _: &str, _: &str, _: u32) -> Done<()> {
        Ok(())
    }
    fn dismiss_notification(&self) -> Done<()> {
        Ok(())
    }
}

struct HeldKeys(Arc<SyncMutex<bool>>);

impl KeyWatch for HeldKeys {
    fn hold_cancel_key(&self, hold: bool) {
        *self.0.lock().unwrap() = hold;
    }
}

struct NoWindows;

impl ChatWindows for NoWindows {
    fn press_key(&self, _: &WindowId, _: &str) -> Done<()> {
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
}

/// Trang chat giả: mở micro ngay, hết tiếng thì trả chữ.
fn chat_page(engine: &Rc<Engine>) -> Rc<Cell<bool>> {
    let fails = Rc::new(Cell::new(false));
    let (to_page, mut inbox) = unbounded_channel::<String>();
    let conn = engine.connected(to_page);
    let (engine, failing) = (Rc::clone(engine), Rc::clone(&fails));
    let answer = move |m: Value| engine.on_message(conn, crate::turn::object(m));
    answer(json!({"type": "tabs", "hosts": ["x"], "version": "1", "protocol": 1}));
    answer(
        json!({"type": "info", "host": "x", "ready": true, "active": true, "start": "mic", "mic": false, "visible": true}),
    );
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
    let config = Config {
        endpoint: dir.path().join("s"),
        stats: dir.path().join("stats"),
        extension_dir: None::<PathBuf>,
        trail_ms: Some(0),
        talk_key: Some("F9".parse().unwrap()),
        ..Config::from_env()
    };
    play(Sound::Speech);
    let run = async {
        let engine = Rc::new(Engine::new(config, Arc::new(NoWindows)));
        let states = engine.watch();
        let reporter = Rc::clone(&engine);
        spawn_local(async move { reporter.report_changes().await });
        let page_fails = chat_page(&engine);
        let desk = Arc::new(Desk::default());
        *desk.window.lock().unwrap() = Some("soạn thảo".into());
        let user: Arc<dyn UserDesktop> = Arc::<Desk>::clone(&desk);
        let mut bench = Bench {
            dictation: Dictation::start(&engine, user),
            desk,
            states,
            page_fails,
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

    async fn until(&mut self, wanted: impl Fn(&EngineState) -> bool) -> EngineState {
        let found = timeout(Duration::from_secs(8), self.states.wait_for(wanted)).await;
        found.expect("chờ quá 8 giây").unwrap().clone()
    }

    async fn overlay(&mut self, wanted: Overlay) {
        self.until(|s| s.overlay == wanted).await;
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
