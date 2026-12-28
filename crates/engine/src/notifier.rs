//! Báo bằng thông báo của màn hình làm việc khi không có khung nổi: engine chạy một mình (`vbctl serve`), hoặc ứng dụng trên GNOME,
//! nơi khung báo do tiện ích GNOME của ta vẽ.

use crate::desktop::{Result, UserDesktop};
use crate::settings::{InterfaceLanguage, Language, Settings};
use crate::state::{EngineState, Notice, Overlay};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::watch;
use tokio::task::spawn_blocking;

/// Người đọc thông báo là ai.
#[derive(Clone)]
pub struct Reader {
    /// Đọc ngôn ngữ người dùng chọn, mỗi lần báo, để đổi là có tác dụng ngay.
    pub settings_file: PathBuf,
    /// Người dùng ứng dụng: chỉ họ sang cửa sổ của ứng dụng, không nhắc dòng lệnh.
    pub in_app: bool,
}

/// Chạy tới khi engine tắt.
pub async fn announce(
    mut states: watch::Receiver<EngineState>,
    desktop: Arc<dyn UserDesktop>,
    reader: Reader,
) {
    let mut shown = Overlay::Hidden;
    while states.changed().await.is_ok() {
        let now = states.borrow_and_update().overlay.clone();
        if now == shown {
            continue;
        }
        shown = now.clone();
        let desktop = Arc::clone(&desktop);
        let reader = reader.clone();
        // Chỉ để người dùng biết: không hiện được cũng không làm hỏng lượt nói.
        let told = spawn_blocking(move || {
            let language = language(&reader, system_language().as_deref());
            tell(&*desktop, &now, language, reader.in_app)
        });
        if let Ok(Err(e)) = told.await {
            log::warn!("không hiện được thông báo: {e}");
        }
    }
}

fn language(reader: &Reader, system: Option<&str>) -> InterfaceLanguage {
    let saved = std::fs::read(&reader.settings_file).ok();
    let saved = saved.and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok());
    saved
        .map_or(Language::System, |s| s.language)
        .resolve(system)
}

fn system_language() -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|value| !value.is_empty())
}

fn tell(
    desktop: &dyn UserDesktop,
    overlay: &Overlay,
    language: InterfaceLanguage,
    in_app: bool,
) -> Result<()> {
    let say = |english: &'static str, vietnamese: &'static str| match language {
        InterfaceLanguage::En => english,
        InterfaceLanguage::Vi => vietnamese,
    };
    let get_back = || {
        if in_app {
            say(
                "Open Voice bridge to get it back.",
                "Mở Voice bridge để lấy lại.",
            )
        } else {
            say("Get it back: `vbctl again`.", "Lấy lại: `vbctl again`.")
        }
    };
    let (title, body, millis) = match overlay {
        Overlay::Hidden => return desktop.dismiss_notification(),
        Overlay::Listening { hands_free: false } => {
            (say("● Listening", "● Đang nghe"), String::new(), 0)
        }
        Overlay::Listening { hands_free: true } => {
            (say("● Hands-free", "● Nói rảnh tay"), String::new(), 0)
        }
        Overlay::Processing => (
            say("Transcribing", "Đang chuyển thành chữ"),
            String::new(),
            0,
        ),
        Overlay::OpeningPage { host } => (say("Opening page", "Đang mở trang"), host.clone(), 0),
        Overlay::Cancelled => (say("Cancelled", "Đã hủy"), get_back().into(), 5000),
        Overlay::Interrupted => (
            say("An unfinished sentence", "Còn một câu nói dở"),
            get_back().into(),
            20_000,
        ),
        Overlay::Failed { code, can_retry } => {
            let body = if in_app {
                say(
                    "Open Voice bridge to see why.",
                    "Mở Voice bridge để xem vì sao.",
                )
                .into()
            } else if *can_retry {
                format!("{code}\nThử lại: `vbctl again`, không phải nói lại.")
            } else {
                code.to_string()
            };
            (say("No text yet", "Chưa ra chữ"), body, 8000)
        }
        Overlay::Notice { notice } => match notice {
            Notice::HoldToTalk => (
                say("Hold the key to talk", "Giữ phím để nói"),
                String::new(),
                3000,
            ),
            Notice::Copied => {
                let body = if in_app {
                    say(
                        "The text is in the clipboard. Paste it with Ctrl+V.",
                        "Chữ đang ở clipboard, dán bằng Ctrl+V.",
                    )
                } else {
                    say(
                        "The text is in the clipboard. Paste it with Super+V.",
                        "Chữ đang ở clipboard, dán bằng Super+V.",
                    )
                };
                (say("Not pasted", "Chưa dán"), body.into(), 5000)
            }
            Notice::MaybeIncomplete => (
                say("Some words may be missing", "Có thể thiếu chữ"),
                say(
                    "The page returned less text than usual.",
                    "Trang trả về ít chữ hơn bình thường.",
                )
                .into(),
                5000,
            ),
            Notice::NotSaved => (
                say("This sentence was not saved", "Câu này không được lưu"),
                say(
                    "It could not be written to the history.",
                    "Không ghi được vào lịch sử.",
                )
                .into(),
                5000,
            ),
        },
    };
    desktop.notify(title, &body, millis)
}
