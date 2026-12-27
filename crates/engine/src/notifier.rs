//! Báo bằng thông báo của hệ thống khi engine chạy một mình (`vbctl serve`), không có khung nổi. Chỉ người phát triển thấy,
//! nên chỉ có tiếng Việt.

use crate::desktop::{Result, UserDesktop};
use crate::state::{EngineState, Notice, Overlay};
use std::sync::Arc;
use tokio::sync::watch;
use tokio::task::spawn_blocking;

/// Chạy tới khi engine tắt.
pub async fn announce(mut states: watch::Receiver<EngineState>, desktop: Arc<dyn UserDesktop>) {
    let mut shown = Overlay::Hidden;
    while states.changed().await.is_ok() {
        let now = states.borrow_and_update().overlay.clone();
        if now == shown {
            continue;
        }
        shown = now.clone();
        let desktop = Arc::clone(&desktop);
        // Chỉ để người dùng biết: không hiện được cũng không làm hỏng lượt nói.
        if let Ok(Err(e)) = spawn_blocking(move || tell(&*desktop, &now)).await {
            log::warn!("không hiện được thông báo: {e}");
        }
    }
}

fn tell(desktop: &dyn UserDesktop, overlay: &Overlay) -> Result<()> {
    let (title, body, millis) = match overlay {
        Overlay::Hidden => return desktop.dismiss_notification(),
        Overlay::Listening { hands_free: false } => ("● Đang nghe", String::new(), 0),
        Overlay::Listening { hands_free: true } => ("● Nói rảnh tay", String::new(), 0),
        Overlay::Processing => ("Đang chuyển thành chữ", String::new(), 0),
        Overlay::OpeningPage { host } => ("Đang mở trang", host.clone(), 0),
        Overlay::Cancelled => ("Đã hủy", "Lấy lại: `vbctl again`.".into(), 5000),
        Overlay::Interrupted => (
            "Còn một câu nói dở",
            "Lần trước tắt giữa chừng. Lấy lại: `vbctl again`.".into(),
            20_000,
        ),
        Overlay::Failed { code, can_retry } => {
            let retry = if *can_retry {
                "\nThử lại: `vbctl again`, không phải nói lại."
            } else {
                ""
            };
            ("Chưa ra chữ", format!("{code}{retry}"), 8000)
        }
        Overlay::Notice { notice } => match notice {
            Notice::HoldToTalk => ("Giữ phím để nói", String::new(), 3000),
            Notice::Copied => (
                "Chưa dán",
                "Chữ đang ở clipboard, dán bằng Super+V.".into(),
                5000,
            ),
            Notice::MaybeIncomplete => (
                "Có thể thiếu chữ",
                "Trang trả về ít chữ hơn bình thường.".into(),
                5000,
            ),
            Notice::NotSaved => (
                "Câu này không được lưu",
                "Không ghi được vào lịch sử, xem nhật ký của engine.".into(),
                5000,
            ),
        },
    };
    desktop.notify(title, &body, millis)
}
