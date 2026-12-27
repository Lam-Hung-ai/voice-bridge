//! Những gì phải nhờ hệ điều hành: cửa sổ, clipboard, phím, thông báo. Thêm hệ điều hành mới là thêm một kiểu
//! có đủ `ChatWindows` và `UserDesktop`, phần còn lại của ứng dụng không đổi.

#[cfg(target_os = "linux")]
mod hyprland;
mod unsupported;

use std::io;
use std::sync::Arc;
use thiserror::Error;

/// Định danh cửa sổ theo cách riêng của từng hệ điều hành.
pub type WindowId = String;

#[derive(Debug, Error)]
pub enum DesktopError {
    #[error("chưa hỗ trợ việc này trên hệ điều hành hoặc màn hình làm việc này")]
    Unsupported,
    #[error("không chạy được {0}")]
    Command(&'static str, #[source] io::Error),
    #[error("hệ thống từ chối: {0}")]
    Refused(String),
}

pub type Result<T> = std::result::Result<T, DesktopError>;

/// Cửa sổ ứng dụng của một trang chat.
pub struct ChatWindow<'a> {
    pub url: &'a str,
    /// Lệnh chạy trình duyệt; `None` là trình duyệt mặc định của lớp này.
    pub browser: Option<&'a str>,
    pub profile: &'a str,
    pub hidden: bool,
    /// Trang chỉ chạy khi cửa sổ thật sự được vẽ, nên phải ẩn theo cách vẫn vẽ.
    pub needs_frames: bool,
}

/// Cửa sổ của các trang chat. Mọi hàm đều có thể mất vài chục ms: không gọi thẳng trên luồng của engine.
pub trait ChatWindows: Send + Sync {
    /// Gửi một phím thật tới cửa sổ, kể cả đang ẩn, mà không đổi cửa sổ người dùng đang dùng.
    fn press_key(&self, window: &WindowId, key: &str) -> Result<()>;

    /// Mở trang chat và ẩn đi nếu được yêu cầu. Không được giành focus.
    fn open_chat(&self, chat: &ChatWindow<'_>) -> Result<WindowId>;

    /// Ẩn lại một cửa sổ đã mở.
    fn hide_chat(&self, window: &WindowId, needs_frames: bool) -> Result<()>;

    fn close_chat(&self, window: &WindowId) -> Result<()>;

    /// Dọn những thứ chỉ cần khi còn cửa sổ ẩn.
    fn release_hidden(&self) -> Result<()>;
}

/// Phần màn hình làm việc của người dùng: họ đang ở đâu, clipboard, thông báo. Cũng chậm như trên.
pub trait UserDesktop: Send + Sync {
    /// Cửa sổ đang nhận phím.
    fn active_window(&self) -> Option<WindowId>;

    /// Dán vào cửa sổ đang nhận phím, rồi trả lại clipboard cũ.
    fn paste(&self, text: &str) -> Result<()>;

    fn copy(&self, text: &str) -> Result<()>;

    /// Một thông báo duy nhất, cập nhật tại chỗ. `millis` = 0: giữ tới khi được thay.
    fn notify(&self, title: &str, body: &str, millis: u32) -> Result<()>;

    fn dismiss_notification(&self) -> Result<()>;
}

/// Một hệ điều hành phải làm đủ cả hai phần.
pub trait Desktop: ChatWindows + UserDesktop {}
impl<T: ChatWindows + UserDesktop> Desktop for T {}

pub fn detect() -> Arc<dyn Desktop> {
    #[cfg(target_os = "linux")]
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        return Arc::new(hyprland::Hyprland);
    }
    Arc::new(unsupported::Unsupported)
}
