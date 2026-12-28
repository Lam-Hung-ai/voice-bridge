//! Vài lời gọi hệ điều hành mà không thư viện an toàn nào có. **Crate duy nhất được dùng `unsafe`**: mỗi hàm thật nhỏ, và mỗi khối
//! ghi vì sao đúng.

#[cfg(target_os = "linux")]
pub mod layer_shell;

/// Người dùng đang ở đâu, màn hình có khóa không. Trên Linux các việc này hỏi Hyprland.
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
pub mod session;
#[cfg(windows)]
#[path = "windows.rs"]
pub mod session;

/// Mở ngầm, ẩn, hiện, đóng cửa sổ của trình duyệt. Trên Linux các việc này nhờ Hyprland.
#[cfg(target_os = "macos")]
#[path = "macos_chat.rs"]
pub mod chat_windows;
#[cfg(windows)]
#[path = "windows_chat.rs"]
pub mod chat_windows;
#[cfg(any(windows, target_os = "macos"))]
mod chat_windows_common;
#[cfg(any(windows, target_os = "macos"))]
pub use chat_windows_common::{AppWindow, Moment};
