//! Một lượt nói nhìn từ phía người dùng: nhấn thì nghe, nhả thì chữ vào chỗ con trỏ. Dùng chung cho `vbctl` và ứng dụng.

use crate::client::Client;
use crate::config;
use crate::desktop::{UserDesktop, WindowId};
use crate::turn::Fail;
use voice_bridge_core::error_code::ErrorCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Pasted,
    /// Người dùng đã sang cửa sổ khác nên không dán bừa; chữ nằm ở clipboard.
    CopiedOnly,
}

/// Dán `text` nếu người dùng còn ở cửa sổ `target`.
pub fn insert(
    desktop: &dyn UserDesktop,
    text: &str,
    target: Option<&WindowId>,
) -> Result<Delivery, Fail> {
    if desktop.active_window().as_ref() == target {
        desktop.paste(text)?;
        Ok(Delivery::Pasted)
    } else {
        desktop.copy(text)?;
        Ok(Delivery::CopiedOnly)
    }
}

/// Thông báo chỉ để người dùng biết; không hiện được cũng không làm hỏng lượt nói.
fn tell(desktop: &dyn UserDesktop, title: &str, body: &str, millis: u32) {
    if let Err(e) = desktop.notify(title, body, millis) {
        log::warn!("không hiện được thông báo: {e}");
    }
}

pub async fn press(
    client: &Client,
    desktop: &dyn UserDesktop,
    site: Option<&str>,
) -> Result<(), Fail> {
    match client.ask("start", site, None).await {
        Ok(_) => tell(desktop, "● Đang nghe", "", 0),
        Err(e) => {
            tell(desktop, "Voice bridge", &e.message, 4000);
            return Err(e);
        }
    }
    Ok(())
}

/// Trả về chữ đã chèn.
pub async fn release(client: &Client, desktop: &dyn UserDesktop) -> Result<String, Fail> {
    let target = desktop.active_window();
    let reply = match client.ask("stop", None, None).await {
        Ok(r) => r,
        Err(e) => {
            if matches!(e.code, ErrorCode::NoSpeech | ErrorCode::NotRecording) {
                desktop.dismiss_notification()?;
            } else {
                let body = format!(
                    "{}\nChạy `vbctl retry` để thử lại, không phải nói lại.",
                    e.message
                );
                tell(desktop, "Chưa ra chữ", &body, 8000);
            }
            return Err(e);
        }
    };
    let text = reply["text"].as_str().unwrap_or_default();
    let typed = format!("{text}{}", config::suffix());
    match insert(desktop, &typed, target.as_ref())? {
        Delivery::CopiedOnly => tell(
            desktop,
            "Cửa sổ đã đổi",
            "Chữ đang ở clipboard, dán bằng Super+V.",
            5000,
        ),
        Delivery::Pasted if reply["maybeIncomplete"] == true => tell(
            desktop,
            "Có thể thiếu chữ",
            "Trang trả về ít chữ hơn bình thường.",
            5000,
        ),
        Delivery::Pasted => desktop.dismiss_notification()?,
    }
    Ok(text.to_owned())
}
