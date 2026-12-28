//! Những gì phải nhờ hệ điều hành: cửa sổ, clipboard, phím, thông báo. Thêm hệ điều hành mới là thêm một kiểu
//! có đủ `ChatWindows` và `UserDesktop`, phần còn lại của ứng dụng không đổi.

#[cfg(target_os = "linux")]
mod gnome;
#[cfg(target_os = "linux")]
mod hyprland;
#[cfg(target_os = "linux")]
mod logind;
#[cfg(any(windows, target_os = "macos"))]
mod portable;
#[cfg(not(any(windows, target_os = "macos")))]
mod unsupported;

use crate::browsers::Launch;
use crate::state::KeyStatus;
use std::io;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Instant;
use thiserror::Error;
use voice_bridge_core::shortcut::Shortcut;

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
    pub browser: &'a Launch,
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

    /// Đưa cửa sổ ra trước mặt người dùng, để họ đăng nhập. Chỉ khi chính họ bấm.
    fn show_chat(&self, window: &WindowId) -> Result<()>;

    /// Cửa sổ này còn đó không. Mã cửa sổ có thể được dùng lại, nên phải đúng là cửa sổ trình duyệt.
    fn is_open(&self, window: &WindowId) -> bool;

    fn close_chat(&self, window: &WindowId) -> Result<()>;

    /// Dọn những thứ chỉ cần khi còn cửa sổ ẩn.
    fn release_hidden(&self) -> Result<()>;
}

/// Chuyện xảy ra ở phía người dùng mà lượt nói phải biết. Giờ của phím là lúc phím thật sự đổi, không phải lúc xử lý tới.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserEvent {
    Press {
        at: Instant,
    },
    Release {
        at: Instant,
    },
    Cancel {
        at: Instant,
    },
    KeyStatus(KeyStatus),
    /// Máy sắp ngủ, hoặc không còn nghe được phím.
    Interrupted,
}

pub type Tell = Arc<dyn Fn(UserEvent) + Send + Sync>;

/// Đang nghe phím. Bỏ giá trị này đi là thôi nghe và trả phím lại cho hệ thống.
pub trait KeyWatch: Send + Sync {
    /// Chỉ giữ phím hủy (`Esc`) trong lúc đang thu, còn lại nó thuộc về ứng dụng khác. Không được chờ lâu.
    fn hold_cancel_key(&self, hold: bool);
}

/// Chạy trình duyệt để mở trang này. Trình duyệt đang chạy sẵn thì tiến trình này chỉ nhắn cho nó rồi thoát.
///
/// Cửa sổ kiểu ứng dụng: Chrome không tính nó là cửa sổ duyệt web, nên người dùng tắt rồi mở lại Chrome vẫn được khôi phục tab cũ.
fn start_browser(chat: &ChatWindow<'_>) -> Result<()> {
    let mut command = Command::new(&chat.browser.program);
    command
        .args(&chat.browser.args)
        .arg(format!("--profile-directory={}", chat.profile))
        .arg(format!("--app={}", chat.url))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Nếu trình duyệt đang tắt thì đây chính là trình duyệt người dùng sẽ dùng tiếp: tắt engine bằng Ctrl+C không được kéo nó theo.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    {
        const DETACHED_PROCESS: u32 = 0x8;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x200;
        let flags = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP;
        std::os::windows::process::CommandExt::creation_flags(&mut command, flags);
    }
    let mut browser = command
        .spawn()
        .map_err(|e| DesktopError::Command("trình duyệt", e))?;
    std::thread::spawn(move || browser.wait()); // không ai đợi thì nó thành tiến trình ma sau khi tắt
    Ok(())
}

/// Phần màn hình làm việc của người dùng: họ đang ở đâu, clipboard, phím, thông báo. Cũng chậm như trên.
pub trait UserDesktop: Send + Sync {
    /// Cửa sổ đang nhận phím.
    fn active_window(&self) -> Option<WindowId>;

    /// Màn hình đang khóa: không được dán gì, không được mở micro.
    fn locked(&self) -> bool {
        false
    }

    /// Sắp dán: chép clipboard hiện tại ra trước, để lúc dán không phải đợi. Trả về ngay.
    fn prepare_paste(&self) {}

    /// Dán vào cửa sổ đang nhận phím. `true`: ứng dụng đích đã đọc, clipboard cũ tự quay lại.
    /// `false`: không có ô nào nhận chữ, nên chữ chưa vào đâu cả.
    fn paste(&self, text: &str) -> Result<bool>;

    fn copy(&self, text: &str) -> Result<()>;

    /// Ứng dụng sắp tắt: trả lại clipboard cũ và để nó sống tiếp mà không cần ứng dụng.
    fn leave_clipboard(&self) {}

    /// Nghe phím nói. Kết quả của việc giành phím tới sau, qua [`UserEvent::KeyStatus`].
    fn watch_keys(&self, _talk: &Shortcut, _tell: &Tell) -> Result<Box<dyn KeyWatch>> {
        Err(DesktopError::Unsupported)
    }

    /// Một thông báo duy nhất, cập nhật tại chỗ. `millis` = 0: giữ tới khi được thay.
    fn notify(&self, title: &str, body: &str, millis: u32) -> Result<()>;

    fn dismiss_notification(&self) -> Result<()>;
}

/// Một hệ điều hành phải làm đủ cả hai phần.
pub trait Desktop: ChatWindows + UserDesktop {}
impl<T: ChatWindows + UserDesktop> Desktop for T {}

/// Màn hình làm việc tự vẽ được khung báo (GNOME, qua tiện ích của ta), nên ứng dụng không mở khung nổi của mình: GNOME không có
/// lớp nổi, cửa sổ đó sẽ giành focus của ô đang gõ.
pub fn has_own_indicator() -> bool {
    cfg!(target_os = "linux")
        && std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none()
        && on_gnome()
}

fn on_gnome() -> bool {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    desktop
        .split(':')
        .any(|part| part.eq_ignore_ascii_case("GNOME"))
}

pub fn detect() -> Arc<dyn Desktop> {
    #[cfg(target_os = "linux")]
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        return Arc::new(hyprland::Hyprland::default());
    }
    #[cfg(target_os = "linux")]
    if on_gnome() {
        return Arc::new(gnome::Gnome::default());
    }
    #[cfg(any(windows, target_os = "macos"))]
    return Arc::new(portable::Portable::default());
    #[cfg(not(any(windows, target_os = "macos")))]
    Arc::new(unsupported::Unsupported)
}

/// Báo máy sắp ngủ, và xin hệ điều hành đợi một chút để kịp đóng micro và lấy chữ.
pub struct SleepWatch {
    #[cfg(target_os = "linux")]
    inner: logind::Watch,
}

impl SleepWatch {
    pub fn start(tell: &Tell) -> Self {
        #[cfg(not(target_os = "linux"))]
        let _ = tell; // Windows, macOS: nhận ra lúc máy thức dậy, xem `dictation.rs`
        Self {
            #[cfg(target_os = "linux")]
            inner: logind::Watch::start(Arc::clone(tell)),
        }
    }

    /// Còn lượt chưa có chữ hay không: hết việc thì máy được ngủ ngay.
    pub fn busy(&self, busy: bool) {
        #[cfg(not(target_os = "linux"))]
        let _ = busy;
        #[cfg(target_os = "linux")]
        self.inner.busy(busy);
    }
}
