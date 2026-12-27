//! Windows. Chưa ai chạy thử trên máy thật.

use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{null_mut, read_unaligned};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::RemoteDesktop::{
    WTS_CURRENT_SERVER_HANDLE, WTS_CURRENT_SESSION, WTS_SESSIONSTATE_LOCK, WTSFreeMemory,
    WTSINFOEXW, WTSQuerySessionInformationW, WTSSessionInfoEx,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

/// Số hiệu cửa sổ đang nhận phím.
pub fn active_window() -> Option<isize> {
    // SAFETY: không có tham số; trả về số hiệu hoặc null.
    let window = unsafe { GetForegroundWindow() };
    (!window.is_null()).then_some(window as isize)
}

/// Windows không cho ứng dụng thường gửi phím vào cửa sổ chạy quyền quản trị, và cũng không báo lỗi.
pub fn refuses_our_keys(window: isize) -> bool {
    let mut pid = 0;
    // SAFETY: `pid` là biến cục bộ ghi được; cửa sổ đã đóng thì hàm trả về 0 và để nguyên `pid`.
    unsafe { GetWindowThreadProcessId(window as HWND, &raw mut pid) };
    if pid == 0 {
        return false;
    }
    // SAFETY: chỉ truyền số; số tiến trình không còn thì trả về null.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    let Some(process) = Owned::new(process) else {
        return true; // không được phép cả nhìn vào
    };
    // SAFETY: số hiệu giả của chính tiến trình này, luôn dùng được và không phải đóng.
    let ours = unsafe { GetCurrentProcess() };
    is_elevated(process.0).unwrap_or(true) && !is_elevated(ours).unwrap_or(false)
}

fn is_elevated(process: HANDLE) -> Option<bool> {
    let mut token = null_mut();
    // SAFETY: `process` còn mở vì bên gọi đang giữ; `token` là biến cục bộ ghi được.
    let opened = unsafe { OpenProcessToken(process, TOKEN_QUERY, &raw mut token) };
    let token = Owned::new(token).filter(|_| opened != 0)?;
    let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let size = size_of::<TOKEN_ELEVATION>() as u32;
    let mut written = 0;
    // SAFETY: vùng nhận đúng kiểu và đúng cỡ mà `TokenElevation` đòi hỏi.
    let read = unsafe {
        GetTokenInformation(
            token.0,
            TokenElevation,
            (&raw mut elevation).cast::<c_void>(),
            size,
            &raw mut written,
        )
    };
    (read != 0).then_some(elevation.TokenIsElevated != 0)
}

pub fn locked() -> bool {
    let (mut buffer, mut size) = (null_mut(), 0);
    // SAFETY: hai biến cục bộ ghi được; thành công thì Windows cấp phát `buffer`, ta trả lại bằng `WTSFreeMemory`.
    let read = unsafe {
        WTSQuerySessionInformationW(
            WTS_CURRENT_SERVER_HANDLE,
            WTS_CURRENT_SESSION,
            WTSSessionInfoEx,
            &raw mut buffer,
            &raw mut size,
        )
    };
    if read == 0 || buffer.is_null() {
        return false;
    }
    let whole = size as usize >= size_of::<WTSINFOEXW>();
    // SAFETY: Windows đã ghi trọn một `WTSINFOEXW` vào đó, vì vừa kiểm tra cỡ; đọc kiểu không đòi thẳng hàng.
    let info = whole.then(|| unsafe { read_unaligned(buffer.cast::<WTSINFOEXW>()) });
    // SAFETY: `buffer` do lời gọi trên cấp phát, trả lại đúng một lần, và `info` là bản chép.
    unsafe { WTSFreeMemory(buffer.cast()) };
    info.is_some_and(|info| {
        // SAFETY: mức 1 là mức duy nhất có, nên nhánh này của union luôn là nhánh được ghi.
        let level = unsafe { info.Data.WTSInfoExLevel1 };
        info.Level == 1 && level.SessionFlags == WTS_SESSIONSTATE_LOCK as i32
    })
}

/// Tự đóng khi hết dùng.
struct Owned(HANDLE);

impl Owned {
    fn new(handle: HANDLE) -> Option<Self> {
        (!handle.is_null()).then_some(Self(handle))
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: `Owned` chỉ bọc số hiệu vừa mở được, và chỉ đóng ở đây.
        unsafe { CloseHandle(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chạy trên máy Windows của CI: chỉ cần không hỏng và không báo bừa.
    #[test]
    fn asking_windows_is_harmless() {
        assert!(!locked(), "đang chạy bài thử thì màn hình không khóa");
        assert!(!refuses_our_keys(0), "không có cửa sổ này");
        if let Some(window) = active_window() {
            refuses_our_keys(window);
        }
    }

    #[test]
    fn we_can_read_our_own_rights() {
        // SAFETY: xem `refuses_our_keys`.
        let ours = unsafe { GetCurrentProcess() };
        assert!(is_elevated(ours).is_some());
    }
}
