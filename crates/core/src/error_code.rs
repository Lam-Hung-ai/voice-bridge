//! Mã lỗi đi ra ngoài: giao diện chọn câu theo mã, không đọc câu chi tiết. Đổi tên một mã là đổi contract, xem docs/02, mục 4.

macro_rules! codes {
    ($($(#[$doc:meta])* $name:ident = $wire:literal,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ErrorCode { $($(#[$doc])* $name,)* }

        impl ErrorCode {
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            pub fn as_str(self) -> &'static str {
                match self { $(Self::$name => $wire,)* }
            }

            pub fn parse(wire: &str) -> Option<Self> {
                match wire { $($wire => Some(Self::$name),)* _ => None }
            }
        }
    };
}

codes! {
    // ---------- ứng dụng và extension ----------
    EngineNotRunning = "ENGINE_NOT_RUNNING",
    /// Kết nối đứt giữa chừng, hoặc trả lời sai dạng.
    EngineUnreachable = "ENGINE_UNREACHABLE",
    /// Chương trình khác đang giữ cổng mà extension cần nối tới.
    PortInUse = "PORT_IN_USE",
    ExtensionNotConnected = "EXTENSION_NOT_CONNECTED",
    ExtensionOutdated = "EXTENSION_OUTDATED",
    AppOutdated = "APP_OUTDATED",
    ConsentNeeded = "CONSENT_NEEDED",
    NoChatPage = "NO_CHAT_PAGE",
    // ---------- micro ----------
    NoMicrophone = "NO_MICROPHONE",
    MicrophoneFailed = "MICROPHONE_FAILED",
    MicrophoneLost = "MICROPHONE_LOST",
    // ---------- lượt nói ----------
    Cancelled = "CANCELLED",
    NoSpeech = "NO_SPEECH",
    TappedTooFast = "TAPPED_TOO_FAST",
    NotRecording = "NOT_RECORDING",
    AlreadyRecording = "ALREADY_RECORDING",
    NothingToRetry = "NOTHING_TO_RETRY",
    Busy = "BUSY",
    // ---------- trang chat ----------
    PageDisconnected = "PAGE_DISCONNECTED",
    PageNotResponding = "PAGE_NOT_RESPONDING",
    SignInNeeded = "SIGN_IN_NEEDED",
    /// Không thấy ô nhập: thường là hết đăng nhập, hoặc có hộp thoại che.
    PageNotReady = "PAGE_NOT_READY",
    /// Trang đổi giao diện, không chắc nút nào.
    PageButtonUnknown = "PAGE_BUTTON_UNKNOWN",
    PageMicrophoneFailed = "PAGE_MICROPHONE_FAILED",
    /// Trình duyệt đang chặn micro của trang chat.
    PageMicrophoneBlocked = "PAGE_MICROPHONE_BLOCKED",
    PageReturnedNothing = "PAGE_RETURNED_NOTHING",
    PageTextIncomplete = "PAGE_TEXT_INCOMPLETE",
    PageFailed = "PAGE_FAILED",
    // ---------- lịch sử ----------
    /// Kho lịch sử không đọc được, hoặc người dùng chọn không lưu.
    HistoryUnavailable = "HISTORY_UNAVAILABLE",
    /// Câu này hoặc bản thu của nó đã quá hạn và bị xóa.
    RecordingGone = "RECORDING_GONE",
    // ---------- cài đặt ----------
    /// Chưa qua màn hình đầu: chưa đồng ý, chưa chọn nguồn.
    NotSetUp = "NOT_SET_UP",
    /// Tổ hợp phím không dùng làm phím nói được, ví dụ một chữ cái đứng một mình.
    BadShortcut = "BAD_SHORTCUT",
    /// Không ghi được tệp cài đặt.
    SettingsNotSaved = "SETTINGS_NOT_SAVED",
    // ---------- khác ----------
    Unsupported = "UNSUPPORTED",
    DesktopFailed = "DESKTOP_FAILED",
    FileUnreadable = "FILE_UNREADABLE",
    BadCommand = "BAD_COMMAND",
    Internal = "INTERNAL",
}

impl ErrorCode {
    /// Mã do extension gửi. Không tin nó: chỉ nhận các mã nói về trang, còn lại coi là lỗi chung của trang.
    pub fn from_page(wire: &str) -> Self {
        match Self::parse(wire) {
            Some(
                code @ (Self::PageDisconnected
                | Self::PageNotResponding
                | Self::PageNotReady
                | Self::PageButtonUnknown
                | Self::PageMicrophoneFailed
                | Self::PageMicrophoneBlocked
                | Self::PageReturnedNothing
                | Self::Busy
                | Self::ConsentNeeded
                | Self::SignInNeeded),
            ) => code,
            _ => Self::PageFailed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_survives_the_wire() {
        for code in ErrorCode::ALL {
            assert_eq!(ErrorCode::parse(code.as_str()), Some(*code));
        }
        assert_eq!(ErrorCode::parse("no_speech"), None);
    }

    /// Extension cũ không gửi mã; extension hỏng hoặc bị giả thì gửi gì cũng được.
    #[test]
    fn a_page_can_only_report_page_problems() {
        assert_eq!(
            ErrorCode::from_page("PAGE_NOT_READY"),
            ErrorCode::PageNotReady
        );
        assert_eq!(
            ErrorCode::from_page("SIGN_IN_NEEDED"),
            ErrorCode::SignInNeeded
        );
        for odd in ["", "APP_OUTDATED", "MICROPHONE_LOST", "<script>"] {
            assert_eq!(ErrorCode::from_page(odd), ErrorCode::PageFailed, "{odd}");
        }
    }
}
