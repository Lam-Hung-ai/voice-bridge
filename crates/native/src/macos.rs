//! macOS. Chưa ai chạy thử trên máy thật.

use objc2_app_kit::NSWorkspace;
use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFString, CFType};
use objc2_core_graphics::CGSessionCopyCurrentDictionary;

/// Số tiến trình của ứng dụng đang ở trên cùng.
///
/// `NSWorkspace` chỉ cập nhật khi luồng chính đang chạy vòng lặp của macOS, mà `vbctl serve` thì không. Nên hỏi qua quyền Trợ năng trước.
pub fn active_app() -> Option<i32> {
    if let Some((pid, _)) = crate::chat_windows::front_application() {
        return Some(pid);
    }
    let front = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    Some(front.processIdentifier())
}

pub fn locked() -> bool {
    let Some(session) = CGSessionCopyCurrentDictionary() else {
        return false; // không có phiên đồ họa nào
    };
    let key = CFString::from_static_str("CGSSessionScreenIsLocked");
    is_true(&session, &key)
}

/// Khóa này chỉ có khi màn hình đang khóa, và mang giá trị `true` (CFBoolean) hoặc `1` (CFNumber).
fn is_true(session: &CFDictionary, key: &CFString) -> bool {
    // SAFETY: từ điển phiên của macOS có khóa là CFString và giá trị là đối tượng Core Foundation.
    let session = unsafe { session.cast_unchecked::<CFString, CFType>() };
    let Some(value) = session.get(key) else {
        return false;
    };
    if let Some(yes) = value.downcast_ref::<CFBoolean>() {
        return yes.as_bool();
    }
    let number = value.downcast_ref::<CFNumber>().and_then(CFNumber::as_i64);
    number.is_some_and(|n| n != 0)
}

/// Có ứng dụng đang mở ô nhập mật khẩu: hệ thống giấu mọi phím với ứng dụng nghe ngầm.
pub fn keyboard_is_blocked() -> bool {
    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        safe fn IsSecureEventInputEnabled() -> u8;
    }
    IsSecureEventInputEnabled() != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chạy trên máy macOS của CI: chỉ cần không hỏng và không báo bừa.
    #[test]
    fn asking_macos_is_harmless() {
        assert!(!locked(), "đang chạy bài thử thì màn hình không khóa");
        let _ = (active_app(), keyboard_is_blocked());
    }
}
