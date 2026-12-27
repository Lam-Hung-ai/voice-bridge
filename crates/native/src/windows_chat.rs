//! Cửa sổ chat trên Windows. Các con số và thứ tự ở đây đo trên máy Windows của CI ngày 27/12/2026, xem docs/04, mục "Cửa sổ chat trên
//! Windows và macOS".

use super::chat_windows_common::AppWindow;
use std::path::Path;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromWindow};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, keybd_event,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetClassNameW, GetForegroundWindow, GetWindowLongW,
    GetWindowThreadProcessId, HWND_BOTTOM, HWND_TOP, IsWindowVisible, PostMessageW,
    SHOW_WINDOW_CMD, SW_HIDE, SW_SHOW, SW_SHOWNA, SWP_NOACTIVATE, SWP_NOSIZE, SetForegroundWindow,
    SetWindowLongW, SetWindowPos, ShowWindow, WM_CLOSE, WS_EX_TOOLWINDOW,
};
use windows::core::BOOL;

/// Lớp cửa sổ của mọi trình duyệt nhân Chromium. Ứng dụng Electron cũng dùng tên này, nên phải xét thêm [`app_id`].
const CLASS: &str = "Chrome_WidgetWin_1";
/// Xa mọi màn hình. Tọa độ cửa sổ chỉ tới khoảng ±32.000.
const OUT_OF_SIGHT: (i32, i32) = (-20_000, -20_000);
/// Góc trên của màn hình chính.
const IN_SIGHT: (i32, i32) = (80, 80);

/// Đọc tên ứng dụng của cửa sổ phải qua COM, mà mỗi luồng tự mở COM cho mình.
struct Com(bool);

impl Com {
    fn open() -> Self {
        // SAFETY: gọi được ở mọi luồng. Luồng đã mở COM kiểu khác thì báo lỗi, và ta dùng luôn cái đang có.
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: đi đôi với đúng một lần mở thành công, cùng luồng vì `Com` không ra khỏi hàm nào.
            unsafe { CoUninitialize() };
        }
    }
}

unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
    let list = list.0 as *mut Vec<HWND>;
    // SAFETY: `list` trỏ tới biến `found` của `top_level`, còn sống suốt `EnumWindows` và chỉ luồng này đụng tới.
    let found = unsafe { &mut *list };
    found.push(window);
    BOOL(1)
}

fn top_level() -> Vec<HWND> {
    let mut found: Vec<HWND> = Vec::new();
    let list = LPARAM(&raw mut found as isize);
    // SAFETY: `collect` chỉ dùng `list` trong lúc hàm này chạy. Hỏng giữa chừng thì vẫn dùng được phần đã có.
    if let Err(e) = unsafe { EnumWindows(Some(collect), list) } {
        log::debug!("không xem hết được các cửa sổ: {e}");
    }
    found
}

fn is_chromium(window: HWND) -> bool {
    let mut name = [0; 64];
    // SAFETY: vùng nhận còn sống; cửa sổ đã đóng thì trả về 0.
    let written = unsafe { GetClassNameW(window, &mut name) };
    let name = name.get(..written as usize).unwrap_or_default();
    String::from_utf16_lossy(name) == CLASS
}

/// Tên mà taskbar dùng để gộp cửa sổ, ví dụ `Chrome.claude.ai_/new.Default`. Chrome đặt theo địa chỉ lúc mở và không đổi nữa.
fn app_id(window: HWND) -> Option<String> {
    // SAFETY: cửa sổ đã đóng thì báo lỗi.
    let store: IPropertyStore = unsafe { SHGetPropertyStoreForWindow(window) }.ok()?;
    // SAFETY: khóa là hằng của hệ thống; giá trị trả về tự giải phóng.
    let id = unsafe { store.GetValue(&PKEY_AppUserModel_ID) }.ok()?;
    let id = id.to_string();
    (!id.is_empty()).then_some(id)
}

/// `<số hiệu> <tên ứng dụng>`. Windows dùng lại số hiệu của cửa sổ đã đóng, nên tên phải khớp thì mới đúng là cửa sổ đó.
fn id_of(window: HWND, app: &str) -> String {
    format!("{:x} {app}", window.0 as usize)
}

fn ours(id: &str) -> Option<HWND> {
    let (number, app) = id.split_once(' ')?;
    let window = HWND(usize::from_str_radix(number, 16).ok()? as *mut _);
    let _com = Com::open();
    (is_chromium(window) && app_id(window).as_deref() == Some(app)).then_some(window)
}

pub fn ready() -> bool {
    true
}

/// `program` không cần tới: tên ứng dụng đã có cả tên trình duyệt.
pub fn list(_program: &Path) -> Vec<AppWindow> {
    let _com = Com::open();
    let chromium = top_level().into_iter().filter(|w| is_chromium(*w));
    let named = chromium.filter_map(|w| Some((w, app_id(w)?)));
    named
        .map(|(window, page)| AppWindow {
            id: id_of(window, &page),
            page,
        })
        .collect()
}

pub fn exists(id: &str) -> bool {
    ours(id).is_some()
}

/// Người dùng có thấy nó không. Trình duyệt vừa khởi động có thể tự hiện lại cửa sổ ta đã ẩn.
pub fn is_shown(id: &str) -> bool {
    ours(id).is_some_and(|window| {
        // SAFETY: chỉ truyền số hiệu; không nằm trên màn hình nào thì trả về null.
        let screen = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONULL) };
        // SAFETY: chỉ truyền số hiệu.
        !screen.is_invalid() && unsafe { IsWindowVisible(window) }.as_bool()
    })
}

fn set_shown(window: HWND, how: SHOW_WINDOW_CMD) {
    // SAFETY: chỉ truyền số hiệu. Giá trị trả về là cửa sổ trước đó có hiện hay không, không phải lỗi.
    let _ = unsafe { ShowWindow(window, how) };
}

/// Cửa sổ công cụ thì không có ở taskbar và `Alt+Tab`.
fn on_the_taskbar(window: HWND, shown: bool) {
    // SAFETY: chỉ truyền số; cửa sổ đã đóng thì trả về 0.
    let style = unsafe { GetWindowLongW(window, GWL_EXSTYLE) };
    let tool = WS_EX_TOOLWINDOW.0 as i32;
    let style = if shown { style & !tool } else { style | tool };
    // SAFETY: chỉ đổi cờ kiểu của cửa sổ, không đụng con trỏ nào.
    unsafe { SetWindowLongW(window, GWL_EXSTYLE, style) };
}

fn move_to(window: HWND, order: HWND, (x, y): (i32, i32)) -> bool {
    let only_move = SWP_NOSIZE | SWP_NOACTIVATE;
    // SAFETY: chỉ truyền số.
    unsafe { SetWindowPos(window, Some(order), x, y, 0, 0, only_move) }.is_ok()
}

/// Đưa ra ngoài mọi màn hình. Trang bên trong vẫn chạy như một tab nền.
///
/// Ẩn hẳn bằng `SW_HIDE` thì trình duyệt vừa khởi động tự hiện nó lại; ngoài màn hình thì có hiện lại cũng không ai thấy. Vẫn phải ẩn một
/// nhịp: taskbar chỉ xem lại kiểu cửa sổ lúc nó hiện ra, và cửa sổ đang giữ con trỏ mà bị ẩn thì Windows tự trả con trỏ cho cửa sổ dưới nó.
pub fn hide(id: &str, _needs_frames: bool) -> bool {
    ours(id).is_some_and(|window| {
        set_shown(window, SW_HIDE);
        on_the_taskbar(window, false);
        let moved = move_to(window, HWND_BOTTOM, OUT_OF_SIGHT);
        set_shown(window, SW_SHOWNA);
        moved
    })
}

/// Đưa ra trước mặt. Windows chỉ cho khi người dùng vừa bấm vào ứng dụng của ta.
pub fn show(id: &str) -> bool {
    ours(id).is_some_and(|window| {
        set_shown(window, SW_HIDE);
        on_the_taskbar(window, true);
        let moved = move_to(window, HWND_TOP, IN_SIGHT);
        set_shown(window, SW_SHOW);
        moved && take_focus_from_whoever_has_it(window)
    })
}

/// Như bấm nút đóng.
pub fn close(id: &str) -> bool {
    ours(id).is_some_and(|window| {
        // SAFETY: tin này không mang con trỏ nào.
        unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok()
    })
}

fn thread_of(window: HWND) -> u32 {
    // SAFETY: chỉ truyền số hiệu; cửa sổ đã đóng thì trả về 0.
    unsafe { GetWindowThreadProcessId(window, None) }
}

/// Cửa sổ người dùng đang dùng.
pub struct Front(isize);

fn foreground() -> HWND {
    // SAFETY: không có tham số; trả về số hiệu hoặc null.
    unsafe { GetForegroundWindow() }
}

pub fn front() -> Option<Front> {
    let window = foreground();
    (!window.is_invalid()).then_some(Front(window.0 as isize))
}

/// Cửa sổ chat vừa giành con trỏ thì trả lại. `true`: vừa phải trả.
pub fn give_back(front: &Front, chat: &str, _just_opened: bool) -> bool {
    let user = HWND(front.0 as *mut _);
    let taken = foreground() != user && ours(chat).is_some_and(|window| window == foreground());
    taken && take_focus_from_whoever_has_it(user)
}

/// Windows không cho ứng dụng chạy ngầm đổi cửa sổ đang dùng, nên có hai cách, thử lần lượt. Đo trên máy của CI: cách đầu gần như luôn
/// được, trừ khi cửa sổ đang giữ thuộc trình duyệt vừa khởi động.
fn take_focus_from_whoever_has_it(window: HWND) -> bool {
    ask_from_its_own_thread(window) || {
        nothing_was_typed();
        ask_for_focus(window)
    }
}

/// Hàm này báo thành công cả khi chưa đổi gì, nên phải xem lại.
fn ask_for_focus(window: HWND) -> bool {
    // SAFETY: chỉ truyền số hiệu.
    let _ = unsafe { SetForegroundWindow(window) };
    foreground() == window
}

/// Chung hàng đợi phím với cửa sổ đang giữ con trỏ thì được coi như chính nó nhường.
fn ask_from_its_own_thread(window: HWND) -> bool {
    let holder = thread_of(foreground());
    // SAFETY: không có tham số.
    let me = unsafe { GetCurrentThreadId() };
    // SAFETY: hai số hiệu luồng. Không được phép (cửa sổ quyền quản trị) thì trả về 0.
    let joined = holder != me && unsafe { AttachThreadInput(me, holder, true) }.as_bool();
    let done = ask_for_focus(window);
    if joined {
        // SAFETY: gỡ đúng thứ vừa gắn.
        let _ = unsafe { AttachThreadInput(me, holder, false) };
    }
    done
}

/// Windows nhường quyền cho tiến trình vừa tạo ra phím. Mã 0 không phải phím nào, nên không ứng dụng nào nhận được gì.
fn nothing_was_typed() {
    for flags in [KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP] {
        // SAFETY: chỉ truyền số.
        unsafe { keybd_event(0, 0, flags, 0) };
    }
}
