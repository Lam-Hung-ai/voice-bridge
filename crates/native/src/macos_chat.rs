//! Cửa sổ chat trên macOS, qua quyền Trợ năng, là quyền mà phím nói cũng cần. Thứ tự và cách ẩn ở đây đo trên máy macOS của CI ngày
//! 27/12/2026, xem docs/04, mục "Cửa sổ chat trên Windows và macOS".

use super::chat_windows_common::AppWindow;
use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication};
use objc2_application_services::{AXError, AXIsProcessTrusted, AXUIElement, AXValue, AXValueType};
use objc2_core_foundation::{
    CFArray, CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGPoint,
};
use objc2_core_graphics::{
    CGWindowListCopyWindowInfo, CGWindowListOption, kCGNullWindowID, kCGWindowOwnerPID,
};
use std::collections::BTreeSet;
use std::ffi::{OsStr, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::{NonNull, null};

/// Trình duyệt đang đứng thì thôi, đừng đợi mặc định 6 giây cho mỗi câu hỏi.
const PATIENCE: f32 = 2.0;
/// Ra khỏi mọi màn hình. macOS vẫn để ló khoảng 40 điểm ảnh ở góc, nên trang vẫn được vẽ.
const FAR: CGPoint = CGPoint {
    x: 30_000.0,
    y: 30_000.0,
};
const IN_SIGHT: CGPoint = CGPoint { x: 80.0, y: 80.0 };

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    /// Không có trong tài liệu của Apple, nhưng các ứng dụng quản lý cửa sổ đều dùng từ nhiều năm nay: cách duy nhất để biết đúng là
    /// một cửa sổ khi hỏi từ tiến trình khác hay ở lần chạy sau.
    fn _AXUIElementGetWindow(element: &AXUIElement, number: *mut u32) -> AXError;
}

pub fn ready() -> bool {
    // SAFETY: không có tham số.
    unsafe { AXIsProcessTrusted() }
}

fn attribute(element: &AXUIElement, name: &'static str) -> Option<CFRetained<CFType>> {
    let name = CFString::from_static_str(name);
    let mut value: *const CFType = null();
    // SAFETY: vùng nhận là biến cục bộ; chỉ đọc nó khi thành công.
    let error = unsafe { element.copy_attribute_value(&name, NonNull::from(&mut value)) };
    let value = NonNull::new(value.cast_mut()).filter(|_| error == AXError::Success)?;
    // SAFETY: hàm có chữ "copy" trao cho ta một lần giữ, và đây là chỗ duy nhất nhận nó.
    Some(unsafe { CFRetained::from_raw(value) })
}

fn set(element: &AXUIElement, name: &'static str, value: &CFType) -> bool {
    let name = CFString::from_static_str(name);
    // SAFETY: cả hai còn sống suốt lời gọi. Sai kiểu giá trị thì báo lỗi, không hỏng.
    let error = unsafe { element.set_attribute_value(&name, value) };
    error == AXError::Success
}

fn perform(element: &AXUIElement, action: &'static str) -> bool {
    let action = CFString::from_static_str(action);
    // SAFETY: tên còn sống suốt lời gọi; phần tử không có việc này thì báo lỗi.
    let error = unsafe { element.perform_action(&action) };
    error == AXError::Success
}

fn move_to(element: &AXUIElement, mut place: CGPoint) -> bool {
    let at = NonNull::from(&mut place).cast::<c_void>();
    // SAFETY: `at` trỏ tới một `CGPoint` còn sống, đúng kiểu khai trong tham số đầu; hàm chép lại ngay.
    let place = unsafe { AXValue::new(AXValueType::CGPoint, at) };
    place.is_some_and(|place| set(element, "AXPosition", &place))
}

/// Mọi tiến trình đang có cửa sổ. Hỏi thẳng hệ thống vẽ cửa sổ, vì danh sách của `NSWorkspace` chỉ mới khi luồng chính đang chạy.
fn owners() -> BTreeSet<i32> {
    let windows = CGWindowListCopyWindowInfo(CGWindowListOption::OptionAll, kCGNullWindowID);
    let Some(windows) = windows else {
        return BTreeSet::new();
    };
    // SAFETY: tài liệu của Apple: mảng các từ điển có khóa là CFString và giá trị là đối tượng Core Foundation.
    let windows: CFRetained<CFArray<CFDictionary<CFString, CFType>>> =
        unsafe { CFRetained::cast_unchecked(windows) };
    // SAFETY: hằng của hệ thống, có từ lúc nạp thư viện.
    let owner = unsafe { kCGWindowOwnerPID };
    let pids = windows.iter().filter_map(|window| {
        let pid = window.get(owner)?;
        pid.downcast_ref::<CFNumber>()?.as_i32()
    });
    pids.collect()
}

fn program_of(pid: i32) -> Option<PathBuf> {
    let mut path = [0_u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let size = path.len() as u32;
    // SAFETY: vùng nhận còn sống và đúng cỡ đã báo; tiến trình không còn thì trả về 0.
    let written = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), size) };
    let path = path.get(..usize::try_from(written).ok()?)?;
    (!path.is_empty()).then(|| PathBuf::from(OsStr::from_bytes(path)))
}

struct Window {
    element: CFRetained<AXUIElement>,
    number: u32,
}

fn number_of(element: &AXUIElement) -> Option<u32> {
    let mut number = 0;
    // SAFETY: vùng nhận là biến cục bộ; phần tử không phải cửa sổ thì báo lỗi.
    let error = unsafe { _AXUIElementGetWindow(element, &raw mut number) };
    (error == AXError::Success && number != 0).then_some(number)
}

fn application(pid: i32) -> CFRetained<AXUIElement> {
    // SAFETY: số tiến trình không còn thì vẫn được một phần tử, hỏi gì cũng báo lỗi.
    let application = unsafe { AXUIElement::new_application(pid) };
    // SAFETY: chỉ truyền số.
    unsafe { application.set_messaging_timeout(PATIENCE) };
    application
}

fn windows_of(pid: i32) -> Vec<Window> {
    let list = attribute(&application(pid), "AXWindows");
    let list = list.and_then(|list| list.downcast::<CFArray>().ok());
    let Some(list) = list else {
        return Vec::new();
    };
    // SAFETY: `AXWindows` luôn là mảng các phần tử Trợ năng.
    let list: CFRetained<CFArray<AXUIElement>> = unsafe { CFRetained::cast_unchecked(list) };
    let known = |element: CFRetained<AXUIElement>| {
        let number = number_of(&element)?;
        Some(Window { element, number })
    };
    list.iter().filter_map(known).collect()
}

fn ours(id: &str) -> Option<(i32, Window)> {
    let (pid, number) = id.split_once(':')?;
    let (pid, number) = (pid.parse().ok()?, number.parse::<u32>().ok()?);
    let mut windows = windows_of(pid).into_iter();
    windows.find(|w| w.number == number).map(|w| (pid, w))
}

/// Mọi cửa sổ của trình duyệt này, kèm địa chỉ của trang đang mở trong đó.
pub fn list(program: &Path) -> Vec<AppWindow> {
    let wanted = program
        .canonicalize()
        .unwrap_or_else(|_| program.to_owned());
    let same = |pid: &i32| program_of(*pid).is_some_and(|path| path == wanted);
    let windows = owners().into_iter().filter(same).flat_map(|pid| {
        let windows = windows_of(pid).into_iter();
        windows.map(move |window| (pid, window))
    });
    let described = windows.map(|(pid, window)| {
        let page = attribute(&window.element, "AXDocument");
        let page = page.and_then(|page| page.downcast::<CFString>().ok());
        AppWindow {
            id: format!("{pid}:{}", window.number),
            page: page.map(|page| page.to_string()).unwrap_or_default(),
        }
    });
    described.collect()
}

pub fn exists(id: &str) -> bool {
    ours(id).is_some()
}

/// Chưa thu nhỏ.
pub fn is_shown(id: &str) -> bool {
    let minimized = |(_, window): (i32, Window)| attribute(&window.element, "AXMinimized");
    let minimized = ours(id).and_then(minimized);
    let minimized = minimized.and_then(|value| value.downcast::<CFBoolean>().ok());
    minimized.is_some_and(|minimized| !minimized.as_bool())
}

/// Thu nhỏ: trang bên trong vẫn chạy như một tab nền. Trang phải được vẽ thì dời ra góc màn hình.
pub fn hide(id: &str, needs_frames: bool) -> bool {
    ours(id).is_some_and(|(_, window)| {
        if needs_frames {
            move_to(&window.element, FAR)
        } else {
            set(&window.element, "AXMinimized", CFBoolean::new(true))
        }
    })
}

pub fn show(id: &str) -> bool {
    let Some((pid, window)) = ours(id) else {
        return false;
    };
    set(&window.element, "AXMinimized", CFBoolean::new(false));
    move_to(&window.element, IN_SIGHT);
    perform(&window.element, "AXRaise") && activate(pid)
}

fn activate(pid: i32) -> bool {
    let application = NSRunningApplication::runningApplicationWithProcessIdentifier(pid);
    let options = NSApplicationActivationOptions::empty();
    application.is_some_and(|application| application.activateWithOptions(options))
}

pub fn close(id: &str) -> bool {
    let button = ours(id).and_then(|(_, window)| attribute(&window.element, "AXCloseButton"));
    let button = button.and_then(|button| button.downcast::<AXUIElement>().ok());
    button.is_some_and(|button| perform(&button, "AXPress"))
}

/// Ứng dụng người dùng đang dùng, và cửa sổ nào của nó.
pub struct Front {
    pid: i32,
    window: Option<u32>,
}

pub fn front() -> Option<Front> {
    let (pid, application) = front_application()?;
    Some(Front {
        pid,
        window: focused_window(&application),
    })
}

/// Hỏi thẳng hệ thống, nên đúng cả khi chương trình không chạy vòng lặp của macOS.
pub(crate) fn front_application() -> Option<(i32, CFRetained<AXUIElement>)> {
    // SAFETY: không có tham số.
    let system = unsafe { AXUIElement::new_system_wide() };
    let application = attribute(&system, "AXFocusedApplication")?;
    let application = application.downcast::<AXUIElement>().ok()?;
    let mut pid = 0;
    // SAFETY: vùng nhận là biến cục bộ.
    let error = unsafe { application.pid(NonNull::from(&mut pid)) };
    (error == AXError::Success).then_some((pid, application))
}

fn focused_window(application: &AXUIElement) -> Option<u32> {
    let window = attribute(application, "AXFocusedWindow")?;
    number_of(&*window.downcast::<AXUIElement>().ok()?)
}

/// Trình duyệt vừa nhảy ra trước vì cửa sổ chat thì trả lại. `true`: vừa phải trả.
///
/// `just_opened`: cửa sổ vừa mở xong. Cửa sổ chat thu nhỏ thì macOS chuyển sang cửa sổ khác của trình duyệt, nên lúc này phải trả cả khi
/// con trỏ không nằm ở cửa sổ chat. Sau đó thì là người dùng tự chuyển sang trình duyệt.
pub fn give_back(user: &Front, chat: &str, just_opened: bool) -> bool {
    let Some((browser, chat)) = chat.split_once(':') else {
        return false;
    };
    let Some(now) = front().filter(|now| now.pid.to_string() == browser) else {
        return false;
    };
    let elsewhere = now.window.is_some_and(|w| w.to_string() != chat);
    if elsewhere && (now.pid == user.pid || !just_opened) {
        return false;
    }
    if let Some(number) = user.window {
        let window = windows_of(user.pid)
            .into_iter()
            .find(|w| w.number == number);
        if let Some(window) = window {
            perform(&window.element, "AXRaise");
        }
    }
    activate(user.pid)
}
