//! Trạng thái engine cho giao diện. Mỗi lần đổi là gửi cả trạng thái, nên bên nhận chậm hay nối giữa chừng cũng không bị lệch.
//!
//! Không bao giờ có nội dung nói ở đây. Mẫu chung với giao diện: `tests/contract/engine-state.json`.

use crate::history::HistoryState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineState {
    pub extension: ExtensionStatus,
    /// Nguồn đã chọn, nguồn chính đứng đầu; rồi tới các trang khác đang mở.
    pub sources: Vec<Source>,
    /// Lượt đang thu. Có thể cùng lúc với `processing`: nói câu sau khi câu trước chưa xong.
    pub recording: Option<RecordingTurn>,
    pub processing: Option<ProcessingTurn>,
    pub last_turn: Option<FinishedTurn>,
    /// `None`: engine này không tự nghe phím.
    pub talk_key: Option<TalkKeyState>,
    /// `None`: engine này không giữ lịch sử.
    pub history: Option<HistoryState>,
    pub overlay: Overlay,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TalkKeyState {
    /// Viết như trong cài đặt, ví dụ `Ctrl+Alt+Space`.
    pub shortcut: String,
    pub status: KeyStatus,
}

/// Phím nói dùng được chưa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum KeyStatus {
    Starting,
    Ready,
    /// Phím đã được gán cho việc khác; ta không giành.
    Taken {
        by: String,
    },
    /// macOS: người dùng chưa cho phép ứng dụng nghe phím.
    NeedsPermission,
    /// GNOME: tiện ích của ta chưa chạy, thường là vì chưa đăng nhập lại từ lúc cài.
    NeedsExtension,
    /// macOS: một ứng dụng đang mở ô mật khẩu nên hệ thống chặn mọi phím.
    Blocked,
    /// Mất kết nối với hệ thống phím.
    Lost,
    Unsupported,
}

/// Khung nổi phải hiện gì. Giao diện chỉ vẽ đúng thứ này; hết giờ hay đổi trạng thái đều do engine quyết.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Overlay {
    #[default]
    Hidden,
    /// Độ to và thời gian ở `recording`.
    Listening {
        hands_free: bool,
    },
    Processing,
    /// Đang mở trang chat để nhận câu vừa nói.
    OpeningPage {
        host: String,
    },
    /// Vừa hủy, còn lấy lại được.
    Cancelled,
    /// Lần trước tắt giữa chừng, còn một câu nói dở. Hỏi người dùng có muốn lấy lại không.
    Interrupted,
    Failed {
        /// Một mã trong `voice_bridge_core::error_code`.
        code: String,
        /// Bản thu còn đó và có tiếng nói.
        can_retry: bool,
    },
    Notice {
        notice: Notice,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Notice {
    /// Vừa chạm một cái rồi thả.
    HoldToTalk,
    /// Không dán vì cửa sổ đã đổi hoặc màn hình đang khóa; chữ nằm ở clipboard.
    Copied,
    MaybeIncomplete,
    /// Đã ra chữ, nhưng không ghi được vào lịch sử.
    NotSaved,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExtensionStatus {
    #[default]
    Disconnected,
    /// Extension cũ hơn ứng dụng.
    Outdated,
    /// Ứng dụng cũ hơn extension.
    AppOutdated,
    NeedsConsent,
    Connected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub host: String,
    pub status: SourceStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceStatus {
    /// Đã chọn nhưng đang đóng. Lần nói sau sẽ tự mở.
    Closed,
    Opening,
    /// Cửa sổ đã mở mà extension không nối về: trình duyệt hoặc tài khoản đó chưa cài extension.
    NoExtension,
    Ready,
    NeedsSignIn,
    /// Trình duyệt đang chặn micro của trang này, người dùng phải tự bỏ chặn.
    MicrophoneBlocked,
    /// Không đòi đăng nhập mà cũng không thấy nút đọc chính tả: có hộp thoại che, trang đổi giao diện, hoặc dùng ngôn ngữ ta chưa biết.
    NoDictation,
    /// Vừa hỏng, nên tạm dùng nguồn khác trước.
    Failing,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingTurn {
    /// Số lượt. Tăng dần, luôn nhỏ hơn 2^53 nên JavaScript giữ được chính xác.
    pub turn: u64,
    pub elapsed_ms: u64,
    /// Độ to giọng nói, 0 tới 1. Tiếng ồn nền là 0.
    pub level: f64,
    /// Chỉ có trong phút cuối, trước khi lượt tự dừng.
    pub ends_in_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessingTurn {
    pub turn: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinishedTurn {
    pub turn: u64,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Outcome {
    Succeeded {
        host: String,
        characters: usize,
        /// Trang trả ít chữ bất thường so với thời gian nói.
        maybe_incomplete: bool,
    },
    Failed {
        /// Một mã trong `voice_bridge_core::error_code`.
        code: String,
    },
}

/// Thứ ứng dụng desktop hiện ra: engine đang ra sao, và khi nó chạy thì mọi thứ bên trong.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EngineView {
    Starting,
    Running {
        state: Box<EngineState>,
    },
    /// Chưa chạy được, vẫn đang thử lại.
    Stopped {
        /// Một mã trong `voice_bridge_core::error_code`.
        code: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use voice_bridge_core::error_code::ErrorCode;

    const SAMPLE: &str = include_str!("../../../tests/contract/engine-state.json");
    const VIEWS: &str = include_str!("../../../tests/contract/engine-view.json");
    const CODES: &str = include_str!("../../../tests/contract/error-codes.json");

    #[test]
    fn the_shared_view_sample_is_exactly_what_we_send() {
        let sample: Value = serde_json::from_str(VIEWS).unwrap();
        let views: Vec<EngineView> = serde_json::from_value(sample.clone()).unwrap();
        assert_eq!(serde_json::to_value(&views).unwrap(), sample);
    }

    /// Giao diện phải có câu cho mọi mã, bằng cả hai ngôn ngữ; nó biết có những mã nào nhờ tệp này.
    #[test]
    fn the_shared_list_has_every_error_code() {
        let listed: Vec<&str> = serde_json::from_str(CODES).unwrap();
        let ours: Vec<&str> = ErrorCode::ALL.iter().map(|c| c.as_str()).collect();
        assert_eq!(listed, ours);
    }

    /// Giao diện đọc cùng tệp này. Đổi tên trường ở một bên là một trong hai bài thử hỏng.
    #[test]
    fn the_shared_sample_is_exactly_what_we_send() {
        let sample: Value = serde_json::from_str(SAMPLE).unwrap();
        let states: Vec<EngineState> = serde_json::from_value(sample.clone()).unwrap();
        assert_eq!(serde_json::to_value(&states).unwrap(), sample);
        assert_eq!(states[0], EngineState::default(), "mẫu đầu là lúc vừa bật");
        for state in &states {
            if let Some(FinishedTurn {
                outcome: Outcome::Failed { code },
                ..
            }) = &state.last_turn
            {
                assert!(ErrorCode::parse(code).is_some(), "{code}");
            }
        }
    }
}
