//! Nối lượt nói với lịch sử: kết quả của lượt nào vào chỗ nấy, và thử lại một câu đã lưu.

use super::{Engine, flag, text};
use crate::history::{EntryId, Outcome};
use crate::turn::{Entry, Fail, Mode, Turn};
use std::cell::RefCell;
use std::rc::Rc;
use tokio::task::spawn_local;
use voice_bridge_core::audio::Recording;
use voice_bridge_core::error_code::ErrorCode;

impl Engine {
    /// Nhận dạng lại một câu vừa nói, bản thu còn trong bộ nhớ.
    pub fn again(self: &Rc<Self>, old: &Turn, site: Option<&str>) -> Result<Rc<Turn>, Fail> {
        let plan = self.plan_or_open(site)?;
        let recording = Rc::clone(&old.recording);
        // Câu đã hủy thì không còn trong lịch sử, lấy lại là một câu mới. Còn lại thì vẫn là câu đó.
        let dropped = old.cancelled.get();
        let entry = |id| {
            old.entry.map(|entry| Entry {
                id: if dropped { id } else { entry.id },
                ..entry
            })
        };
        let t = self.new_turn(plan, None, Mode::Dictate, recording, entry);
        if let Some(entry) = t.entry.filter(|_| dropped) {
            let recording = t.recording.borrow();
            self.history
                .restore(entry.id, entry.spoken_at, recording.frames());
        }
        self.replay(&t);
        Ok(t)
    }

    /// Nhận dạng lại một câu trong lịch sử.
    pub async fn retry_entry(
        self: &Rc<Self>,
        id: EntryId,
        site: Option<&str>,
    ) -> Result<Rc<Turn>, Fail> {
        self.plan_or_open(site)?; // không trang nào mở được thì khỏi đọc đĩa
        let (spoken_at, recording) = self.history.load(id).await?;
        let same = |t: &Rc<Turn>| t.entry.is_some_and(|entry| entry.id == id);
        if self.state.borrow().unfinished.iter().any(same) {
            return Err(Fail::new(ErrorCode::Busy, "đang thử lại câu này rồi"));
        }
        let recording: Rc<RefCell<Recording>> = Rc::new(RefCell::new(recording));
        let entry = |_| Some(Entry { id, spoken_at });
        let t = self.new_turn(
            self.plan_or_open(site)?,
            None,
            Mode::Dictate,
            recording,
            entry,
        );
        self.replay(&t);
        Ok(t)
    }

    fn replay(self: &Rc<Self>, t: &Rc<Turn>) {
        t.end();
        spawn_local(Rc::clone(self).drive(Rc::clone(t)));
        let (this, t) = (Rc::clone(self), Rc::clone(t));
        spawn_local(async move { this.remember(&t).await });
    }

    /// Ghi kết quả của một lượt vào lịch sử. Gọi khi bản thu đã đủ.
    pub(super) async fn remember(&self, t: &Turn) {
        let Some(entry) = t.entry else {
            t.saved.send_replace(Some(true)); // không định lưu
            return;
        };
        let speech = t.recording.borrow().has_speech();
        if t.cancelled.get() || !speech {
            self.history.discard(entry.id);
            t.saved.send_replace(Some(true));
            return;
        }
        let result = t.result().await;
        let outcome = if text(&result, "type") == "error" {
            Outcome::Failed {
                code: ErrorCode::parse(text(&result, "code")).unwrap_or(ErrorCode::Internal),
            }
        } else {
            Outcome::Spoken {
                text: text(&result, "text").to_owned(),
                host: text(&result, "host").to_owned(),
                maybe_incomplete: flag(&result, "maybeIncomplete"),
            }
        };
        let saved = self.history.finish(entry.id, entry.spoken_at, outcome);
        t.saved.send_replace(Some(saved.await));
    }
}
