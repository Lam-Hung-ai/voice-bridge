//! Nơi chưa có lớp riêng. Nhận dạng vẫn chạy qua dòng lệnh; việc cần hệ điều hành thì báo rõ là chưa hỗ trợ.

use super::{ChatWindow, ChatWindows, DesktopError, Result, UserDesktop, WindowId};

pub struct Unsupported;

impl ChatWindows for Unsupported {
    fn press_key(&self, _: &WindowId, _: &str) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn open_chat(&self, _: &ChatWindow<'_>) -> Result<WindowId> {
        Err(DesktopError::Unsupported)
    }
    fn hide_chat(&self, _: &WindowId, _: bool) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn show_chat(&self, _: &WindowId) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn is_open(&self, _: &WindowId) -> bool {
        false
    }
    fn close_chat(&self, _: &WindowId) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn release_hidden(&self) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
}

impl UserDesktop for Unsupported {
    fn active_window(&self) -> Option<WindowId> {
        None
    }
    fn paste(&self, _: &str) -> Result<bool> {
        Err(DesktopError::Unsupported)
    }
    fn copy(&self, _: &str) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn notify(&self, _: &str, _: &str, _: u32) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
    fn dismiss_notification(&self) -> Result<()> {
        Err(DesktopError::Unsupported)
    }
}
