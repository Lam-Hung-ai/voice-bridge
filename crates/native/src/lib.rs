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
