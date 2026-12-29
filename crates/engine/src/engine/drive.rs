//! Điều khiển một lượt nói trên trang: từng lần thử, thử lại, chuyển trang, nhận chữ về.

use super::{Engine, cancelled, flag, millis, nothing_said, number, private_append, text, within};
use crate::Object;
use crate::turn::{Attempt, Fail, Mode, Turn};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::task::spawn_local;
use tokio::time::{sleep, timeout};
use voice_bridge_core::audio::{FRAME_MS, FRAME_SAMPLES, Frame, bytes_of};
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_core::pacer::{Pacer, Progress};
use voice_bridge_core::sources::trail_ms;
use voice_bridge_core::text::{drop_final_stop, looks_cut, single_line};

const TICK: Duration = Duration::from_millis(25);
/// Câu dài hơn thì không phát lại, vì phải đợi thêm đúng bằng độ dài câu.
const LONGEST_REPLAY_SECONDS: f64 = 10.0;
/// Trang báo sẽ tải lại rồi thì chừng này sau là trang cũ phải mất. Ngắn hơn lúc đợi trang mới, 12 giây: đợi hết mà không thấy thì thôi hẳn.
const DYING_PAGE: Duration = Duration::from_secs(10);
/// Đánh dấu bản chữ có một từ bị đứt, xem [`Engine::torn_on_a_fresh_page`].
const TORN: &str = "torn";

impl Engine {
    pub(super) fn on_attempt(self: &Rc<Self>, a: &Rc<Attempt>, m: Object) {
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
                // Vì vậy chỉ dùng mức `trace` cho việc này: `vbctl` in ra màn hình, ứng dụng không bao giờ ghi mức đó ra tệp.
                for row in m
                    .get("trace")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    log::trace!("{:>6} {}", row[0], row[1].as_str().unwrap_or_default());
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
                log::info!("trang tự đóng micro giữa lượt, sẽ mở lại khi còn tiếng nói");
            }
            "result" | "learned" | "error" => a.answer(m),
            "clean" => {
                a.clean.set(true);
                if flag(&m, "reload") {
                    let mut s = self.state.borrow_mut();
                    s.tabs.retain(|(h, _)| *h != a.host);
                    s.settled.remove(&a.host);
                    s.reloading.insert(a.host.clone(), Instant::now());
                }
                if !flag(&m, "clean") {
                    log::warn!("chưa dọn được ô nhập {}", a.host);
                }
            }
            "late" => {
                log::warn!("trang ra thêm chữ sau khi đã trả; lượt sau sẽ chờ lâu hơn");
                if let Some(last) = &mut self.state.borrow_mut().last {
                    last.insert("lateText".into(), json!(text(&m, "text")));
                }
            }
            _ => {}
        }
    }

    pub(super) async fn drive(self: Rc<Self>, t: Rc<Turn>) {
        self.state.borrow_mut().waiting += 1;
        let _page = self.page.lock().await;
        self.state.borrow_mut().waiting -= 1;
        if t.stopped_at.get().is_none() {
            t.wait_ready().await; // chưa có micro thì đừng đụng tới trang
        }
        if t.plan().is_empty() {
            match self.wait_for_a_page(&t).await {
                Ok(plan) => t.set_plan(plan),
                Err(e) => {
                    log::warn!("{} {}", e.code.as_str(), e.message);
                    t.finish(e.to_object());
                    if t.file.is_some() {
                        t.cancel();
                    }
                    return;
                }
            }
        }
        let mut last_error = Fail::new(ErrorCode::NoChatPage, "chưa mở trang nào");
        let mut empty = 0;
        let same_site = t.plan().windows(2).all(|w| w[0] == w[1]);
        for (n, host) in t.plan().iter().enumerate() {
            if t.cancelled.get() {
                break;
            }
            let Err(e) = self.attempt(&t, host, n).await else {
                return;
            };
            log::warn!("{host}: {} {}", e.code.as_str(), e.message);
            let mut s = self.state.borrow_mut();
            // Chưa đăng nhập, bị chặn micro không phải trang hỏng: trang tự báo và đã bị loại. Ghi vào đây thì sửa xong còn bị tránh thêm mười phút.
            let the_user_fixes_it = [ErrorCode::SignInNeeded, ErrorCode::PageMicrophoneBlocked];
            if !the_user_fixes_it.contains(&e.code) {
                s.failed.insert(host.clone(), Instant::now());
            }
            empty += u32::from(e.code == ErrorCode::PageReturnedNothing);
            let give_up = !e.retry && same_site;
            last_error = e;
            if empty == 2 {
                last_error = Fail::new(
                    ErrorCode::PageReturnedNothing,
                    "hai trang đều không nghe ra lời nào",
                );
                s.failed.remove(host);
                s.failed.remove(&t.plan()[0]);
                break;
            }
            if give_up {
                break;
            }
        }
        if let Some(mut best) = t.best.take().filter(|_| !t.cancelled.get()) {
            best.insert("maybeIncomplete".into(), json!(true));
            return self.deliver(&t, best);
        }
        if t.cancelled.get() {
            last_error = cancelled();
        }
        last_error.retry = false;
        t.finish(last_error.to_object());
        if t.file.is_some() {
            t.cancel();
        }
    }

    async fn attempt(self: &Rc<Self>, t: &Turn, host: &str, n: usize) -> Result<(), Fail> {
        let before = t.replayed.get();
        let result = self.attempt_once(t, host, n).await;
        let Err(failure) = &result else {
            return result;
        };
        if t.replayed.get() != before {
            log::info!("{host}: trang vừa mở bị đứng giữa câu, phát lại");
            return self.attempt_once(t, host, n).await;
        }
        // Trang sắp tải lại còn kịp báo mình dùng được lần cuối, nên lượt này vào trúng trang cũ. Trang mới chưa hề được thử.
        let reloading = within(self.state.borrow().reloading.get(host), DYING_PAGE);
        if failure.code == ErrorCode::PageDisconnected && reloading {
            log::info!("{host}: trang cũ vừa mất, thử lại trên trang mới");
            return self.attempt_once(t, host, n).await;
        }
        result
    }

    async fn attempt_once(self: &Rc<Self>, t: &Turn, host: &str, n: usize) -> Result<(), Fail> {
        let patient = {
            let s = self.state.borrow();
            n > 0
                || within(s.reloading.get(host), Duration::from_secs(15))
                || within(s.lost.as_ref(), Duration::from_secs(10))
        };
        let limit = Duration::from_millis(if patient { 12_000 } else { 500 });
        if !self.wait_tab(host, limit).await {
            return Err(Fail::retry(
                ErrorCode::PageDisconnected,
                format!("tab {host} không còn kết nối"),
            ));
        }
        let trail = self.config.trail_ms.unwrap_or_else(|| trail_ms(host));
        let mut pacer = Pacer::new(self.config.tail_frames, trail);
        if !self.state.borrow().settled.contains(host) {
            pacer = pacer.for_fresh_page();
        }
        let a = self.new_attempt(host, Rc::clone(&t.recording), pacer);
        spawn_local(Rc::clone(self).pump(Rc::clone(&a)));
        let result = self.converse(t, &a, n).await;
        if result.is_err() {
            self.tick(&a, "cancel", false);
        }
        a.dead.set(true);
        let mut s = self.state.borrow_mut();
        s.attempt = None;
        if a.hearing_since.get().is_some() && s.owner.contains_key(host) {
            s.settled.insert(host.to_owned());
        }
        drop(s);
        result
    }

    pub(super) fn new_attempt(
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
            json!({"type": "tick", "id": a.id, "want": want, "next": next}),
        );
    }

    async fn converse(&self, t: &Turn, a: &Attempt, n: usize) -> Result<(), Fail> {
        let begun = Instant::now();
        let mut limit: Option<Instant> = None;
        let mut backlog = None;
        self.send(
            &a.host,
            json!({"type": "begin", "id": a.id, "input": "page",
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
                let why = if t.cancelled.get() {
                    cancelled()
                } else {
                    nothing_said()
                };
                t.finish(why.to_object());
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
                return Err(Fail::retry(
                    ErrorCode::PageNotResponding,
                    "trang không phản hồi",
                ));
            }
            if limit.is_some_and(|l| Instant::now() > l) {
                if t.finished() {
                    break;
                }
                return Err(Fail::retry(
                    ErrorCode::PageNotResponding,
                    "hết giờ chờ trang",
                ));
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
                    || Fail::retry(ErrorCode::PageFailed, "trang kết thúc bất thường"),
                    |m| Fail {
                        code: ErrorCode::from_page(text(m, "code")),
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
            a.reply.replace(Some(retry(
                ErrorCode::PageReturnedNothing,
                format!("trang không trả chữ nào{hint}"),
            )));
            return false;
        }
        let mut r = self.pack(t, a, &reply, begun, backlog);
        let length = |r: &Object| text(r, "text").chars().count();
        let rec = a.recording.borrow();
        // Bản bị đứt dài hơn chỉ vì có từ lặp, nên chỉ hơn được bản nghi thiếu chữ.
        let better = |b: &Object| {
            length(b) > length(&r) && (!flag(b, TORN) || looks_cut(text(&r, "text"), &rec))
        };
        if let Some(best) = t.best.take().filter(better) {
            r = best;
            if flag(&r, TORN) {
                r.insert("maybeIncomplete".into(), json!(true));
            }
        }
        if self.torn_on_a_fresh_page(t, a) {
            if rec.seconds() < LONGEST_REPLAY_SECONDS {
                r.insert(TORN.into(), json!(true));
                t.best.replace(Some(r));
                t.replayed.set(true);
                a.reply.replace(Some(retry(
                    ErrorCode::PageTextIncomplete,
                    "trang vừa mở bị đứng giữa câu",
                )));
                return false;
            }
            r.insert("maybeIncomplete".into(), json!(true));
        }
        if !learn && looks_cut(text(&r, "text"), &rec) {
            let elsewhere = t.plan().get(n + 1).is_some_and(|h| *h != a.host);
            if elsewhere && rec.seconds() < 20.0 {
                let chars = text(&r, "text").chars().count();
                t.best.replace(Some(r));
                a.reply.replace(Some(retry(
                    ErrorCode::PageTextIncomplete,
                    format!("nghi thiếu chữ ({chars} ký tự)"),
                )));
                return false;
            }
            r.insert("maybeIncomplete".into(), json!(true));
        }
        drop(rec);
        self.deliver(t, r);
        true
    }

    /// Trang đứng lâu hơn lớp đệm dày nhất thì một từ bị đứt thành hai, và chữ ra sai mà không ai biết. Chỉ xét câu đầu sau khi mở
    /// trang: lúc đó trang còn chạy mã khởi động, phát lại thì nó đã xong. Các câu sau, trang thật hụt một chút vẫn nghe đủ chữ.
    fn torn_on_a_fresh_page(&self, t: &Turn, a: &Attempt) -> bool {
        t.mode == Mode::Dictate
            && !t.replayed.get()
            && a.pacer.borrow().stats.gaps > 0
            && !self.state.borrow().settled.contains(&a.host)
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
            "settledBy",
            "unlockedBy",
        ]
        .into_iter()
        .filter_map(|k| Some((k.to_owned(), m.get(k).filter(|v| !v.is_null())?.clone())))
        .collect();
        let clean = single_line(text(m, "text"));
        let clean = drop_final_stop(&clean);
        r.insert("text".into(), json!(clean));
        r.insert("host".into(), json!(a.host));
        let since = |from: Option<Instant>, to: Option<Instant>| match (from, to) {
            (Some(a), Some(b)) => millis(b - a),
            _ => Value::Null,
        };
        let mut ms = m
            .get("ms")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        ms.insert("micOpen".into(), since(Some(begun), a.hearing_since.get()));
        ms.insert("backlog".into(), json!(backlog));
        ms.insert("drain".into(), since(t.stopped_at.get(), a.ended_at.get()));
        ms.insert(
            "extraCapture".into(),
            since(t.stopped_at.get(), t.closed_at.get()),
        );
        r.insert("ms".into(), Value::Object(ms));
        let (floor, top) = rec.floor_and_top();
        r.insert(
            "noiseVoiceLevels".into(),
            json!([floor.round(), top.round()]),
        );
        r.insert("skippedSilenceMs".into(), json!(stats.skipped * FRAME_MS));
        let spoken = ((rec.loud_frames() * FRAME_MS) as f64 / 1000.0).max(0.5);
        let rate = clean.chars().count() as f64 / spoken; // ký tự trên giây có tiếng
        r.insert("charsPerSecond".into(), json!((rate * 10.0).round() / 10.0));
        if stats.gaps > 0 {
            r.insert("gaps".into(), json!(stats.gaps));
        }
        if let Some((lo, hi)) = stats.lead {
            r.insert("pageBufferMs".into(), json!([lo.round(), hi.round()]));
        }
        r.insert("targetBufferMs".into(), json!(stats.want));
        r.insert("quietGaps".into(), json!(stats.quiet_gaps));
        if a.host != t.plan()[0] {
            r.insert(
                "failover".into(),
                json!(format!("{} -> {}", t.plan()[0], a.host)),
            );
        }
        r.insert("segments".into(), json!(a.segments.get()));
        if t.replayed.get() {
            r.insert("replayed".into(), json!(true));
        }
        r
    }

    fn deliver(&self, t: &Turn, r: Object) {
        let host = text(&r, "host").to_owned();
        t.finish(r.clone());
        let Some(done) = t.outcome() else { return };
        let total = done["ms"]["total"].as_f64().unwrap_or(0.0) / 1000.0;
        log::info!(
            "{host}  {total:.2} giây  {} ký tự",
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
        let row = json!({"time": now, "host": host, "recordedSeconds": r["recordedSeconds"], "segments": r["segments"],
            "charsPerSecond": r["charsPerSecond"], "noiseVoiceLevels": r["noiseVoiceLevels"], "settledBy": r.get("settledBy"),
            "gaps": r.get("gaps"), "replayed": r.get("replayed"), "ms": r["ms"]});
        if let Err(e) = private_append(&self.config.stats).and_then(|mut f| writeln!(f, "{row}")) {
            log::warn!("không ghi được số đo: {e}");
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
                    json!({"type": "pcm", "id": a.id, "n": s.seq, "first": s.first,
                        "waiting": s.waiting_ms, "t": a.clock_ms().round(), "d": encode(rec.frame(s.frame))}),
                );
            }
            if pacer.check(&rec, a.clock_ms()) {
                a.wake.notify_one();
            }
        }
    }
}

impl Attempt {
    pub(super) fn lost(&self, why: &str) {
        self.answer(retry(ErrorCode::PageDisconnected, why));
        self.clean.set(true);
        self.wake.notify_one();
    }
}

fn retry(code: ErrorCode, message: impl Into<String>) -> Object {
    Fail::retry(code, message).to_object()
}

fn encode(frame: Option<&Frame>) -> String {
    BASE64.encode(bytes_of(frame.unwrap_or(&[0; FRAME_SAMPLES])))
}
