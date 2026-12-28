//! Báo trạng thái cho giao diện: gom từ `State`, gửi khi có gì đổi. Không ai nghe thì gần như không tốn gì.

use super::capture::LONGEST_TURN;
use super::pages::{PROTOCOL, microphone_blocked, usable};
use super::{Engine, State, flag, text, within};
use crate::Object;
use crate::history::HistoryState;
use crate::state::{
    EngineState, ExtensionStatus, FinishedTurn, Outcome, Overlay, ProcessingTurn, RecordingTurn,
    Source, SourceStatus,
};
use serde_json::Value;
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::timeout;
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_core::sources::COOLDOWN;

/// Nhịp của sóng âm và đồng hồ khi đang thu.
const WHILE_RECORDING: Duration = Duration::from_millis(50);
/// Lúc rảnh vẫn xem lại chừng này một lần, phòng khi có chỗ đổi trạng thái mà quên báo.
const WHEN_IDLE: Duration = Duration::from_secs(1);
/// Báo trước khi lượt tự dừng vì quá dài.
const LAST_MINUTE: Duration = Duration::from_secs(60);

impl Engine {
    /// Nhận trạng thái hiện tại rồi mọi thay đổi sau đó. Bên nhận chậm thì bỏ qua các bản cũ, chỉ thấy bản mới nhất.
    pub fn watch(&self) -> watch::Receiver<EngineState> {
        self.feed.subscribe()
    }

    /// Chạy suốt đời engine.
    pub async fn report_changes(&self) {
        let mut history = self.history.watch();
        loop {
            let recording = self.state.borrow().recording.is_some();
            let pause = if recording {
                WHILE_RECORDING
            } else {
                WHEN_IDLE
            };
            let _ = timeout(pause, async {
                tokio::select! {
                    () = self.changed.notified() => {}
                    () = next_change(&mut history) => {}
                }
            })
            .await;
            let now = self.state.borrow_mut().report(self.history.state());
            self.feed.send_if_modified(|old| {
                let changed = *old != now;
                if changed {
                    *old = now;
                }
                changed
            });
        }
    }
}

/// Không giữ lịch sử thì không bao giờ có gì đổi.
async fn next_change(history: &mut watch::Receiver<Option<HistoryState>>) {
    if history.changed().await.is_err() {
        std::future::pending().await
    }
}

impl State {
    fn report(&mut self, history: Option<HistoryState>) -> EngineState {
        self.unfinished.retain(|t| {
            let Some(result) = t.outcome() else {
                return true;
            };
            self.finished = Some(FinishedTurn {
                turn: t.id,
                outcome: outcome(&result),
            });
            false
        });
        let recording = self
            .recording
            .as_ref()
            .filter(|t| t.stopped_at.get().is_none() && !t.finished());
        let processing = self
            .unfinished
            .iter()
            // Lượt đã bỏ còn phải đợi trang dọn xong, nhưng không ai chờ chữ của nó.
            .find(|t| t.stopped_at.get().is_some() && !t.cancelled.get());
        // Đọc từ tệp là việc của dòng lệnh, không phải người dùng đang nói.
        let overlay = if recording.is_some_and(|t| t.file.is_none()) {
            Overlay::Listening {
                hands_free: self.shown.hands_free,
            }
        } else if self.shown.message != Overlay::Hidden {
            self.shown.message.clone()
        } else if processing.is_some_and(|t| t.file.is_none()) {
            match &self.waiting_for {
                Some(host) => Overlay::OpeningPage { host: host.clone() },
                None => Overlay::Processing,
            }
        } else {
            Overlay::Hidden
        };
        EngineState {
            extension: self.extension_status(),
            sources: self.sources(),
            recording: recording.map(|t| RecordingTurn {
                turn: t.id,
                elapsed_ms: t.started.elapsed().as_millis() as u64,
                level: (t.recording.borrow().meter() * 100.0).round() / 100.0,
                ends_in_ms: LONGEST_TURN
                    .checked_sub(t.started.elapsed())
                    .filter(|left| *left <= LAST_MINUTE)
                    .map(|left| left.as_millis() as u64),
            }),
            processing: processing.map(|t| ProcessingTurn { turn: t.id }),
            last_turn: self.finished.clone(),
            talk_key: self.shown.talk_key.clone(),
            history,
            overlay,
        }
    }

    /// Nguồn đã chọn trước, theo đúng thứ tự người dùng xếp; rồi tới các trang khác đang mở.
    fn sources(&self) -> Vec<Source> {
        let chosen = self.chosen_hosts();
        let others = self.tabs.iter().map(|(host, _)| host.clone());
        let others: Vec<String> = others.filter(|h| !chosen.contains(h)).collect();
        let source = |host: String| Source {
            status: self.source_status(&host),
            host,
        };
        chosen.into_iter().chain(others).map(source).collect()
    }

    fn source_status(&self, host: &str) -> SourceStatus {
        match self.tab(host) {
            Some(tab) if usable(tab) && within(self.failed.get(host), COOLDOWN) => {
                SourceStatus::Failing
            }
            Some(tab) if usable(tab) => SourceStatus::Ready,
            _ if self.is_opening(host) => SourceStatus::Opening,
            Some(tab) if tab.is_empty() => SourceStatus::Opening,
            Some(tab) if flag(tab, "signIn") => SourceStatus::NeedsSignIn,
            Some(tab) if microphone_blocked(tab) => SourceStatus::MicrophoneBlocked,
            Some(_) => SourceStatus::NoDictation,
            None if self.lacks_extension(host) => SourceStatus::NoExtension,
            None => SourceStatus::Closed,
        }
    }

    fn extension_status(&self) -> ExtensionStatus {
        match self.protocol {
            _ if self.conns.is_empty() => ExtensionStatus::Disconnected,
            Some(p) if p < PROTOCOL => ExtensionStatus::Outdated,
            Some(p) if p > PROTOCOL => ExtensionStatus::AppOutdated,
            _ if self.no_consent => ExtensionStatus::NeedsConsent,
            _ => ExtensionStatus::Connected,
        }
    }
}

fn outcome(result: &Object) -> Outcome {
    if text(result, "type") == "error" {
        let code = ErrorCode::parse(text(result, "code")).unwrap_or(ErrorCode::Internal);
        return Outcome::Failed {
            code: code.as_str().to_owned(),
        };
    }
    Outcome::Succeeded {
        host: text(result, "host").to_owned(),
        characters: text(result, "text").chars().count(),
        maybe_incomplete: result.get("maybeIncomplete") == Some(&Value::Bool(true)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::turn::Fail;
    use serde_json::json;

    #[test]
    fn what_was_said_never_reaches_the_interface() {
        let result = crate::turn::object(
            json!({"type": "result", "text": "bí mật", "host": "claude.ai", "maybeIncomplete": true}),
        );
        let shown = outcome(&result);
        assert_eq!(
            shown,
            Outcome::Succeeded {
                host: "claude.ai".into(),
                characters: 6,
                maybe_incomplete: true
            }
        );
        assert!(!serde_json::to_string(&shown).unwrap().contains("mật"));
        let failed = Fail::new(ErrorCode::PageButtonUnknown, "Các nút: bí mật").to_object();
        assert_eq!(
            outcome(&failed),
            Outcome::Failed {
                code: "PAGE_BUTTON_UNKNOWN".into()
            }
        );
    }
}
