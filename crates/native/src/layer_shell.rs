//! Biến một cửa sổ GTK thành lớp nổi trên cùng, ở giữa cạnh trên hoặc cạnh dưới màn hình, **không bao giờ nhận bàn phím**.
//!
//! Cửa sổ thường không làm được việc này trên Wayland: hiện ra là giành focus của cửa sổ người dùng đang gõ.

use gtk::glib::object::{Cast, IsA};
use gtk::glib::translate::ToGlibPtr;
use gtk::prelude::{GtkWindowExt, WidgetExt};

/// Khai báo theo `gtk-layer-shell.h` bản 0.6 trở lên.
mod c {
    use gtk::ffi::GtkWindow;
    use std::ffi::{c_char, c_int};

    pub const LAYER_OVERLAY: c_int = 3;
    pub const EDGE_TOP: c_int = 2;
    pub const EDGE_BOTTOM: c_int = 3;
    pub const KEYBOARD_NONE: c_int = 0;

    #[link(name = "gtk-layer-shell")]
    unsafe extern "C" {
        pub safe fn gtk_layer_is_supported() -> c_int;
        pub fn gtk_layer_init_for_window(window: *mut GtkWindow);
        pub fn gtk_layer_set_namespace(window: *mut GtkWindow, name: *const c_char);
        pub fn gtk_layer_set_layer(window: *mut GtkWindow, layer: c_int);
        pub fn gtk_layer_set_anchor(window: *mut GtkWindow, edge: c_int, anchor: c_int);
        pub fn gtk_layer_set_margin(window: *mut GtkWindow, edge: c_int, margin: c_int);
        pub fn gtk_layer_set_keyboard_mode(window: *mut GtkWindow, mode: c_int);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
}

/// Gọi trước khi cửa sổ hiện lần đầu, rồi [`stick_to`] để chọn chỗ. `false`: màn hình làm việc này không có giao thức layer-shell (X11, GNOME),
/// cửa sổ được để nguyên.
pub fn float(window: &impl IsA<gtk::Window>) -> bool {
    if c::gtk_layer_is_supported() == 0 {
        return false;
    }
    let window: &gtk::Window = window.upcast_ref();
    let raw = window.to_glib_none().0;
    // SAFETY cho mọi khối dưới đây: `raw` là cửa sổ GTK còn sống, vì `window` được mượn tới hết hàm. `gtk::Window` không phải `Send`
    // nên ta chắc chắn đang ở luồng của GTK, đúng như thư viện C đòi hỏi.
    // SAFETY: xem trên.
    unsafe { c::gtk_layer_init_for_window(raw) };
    // SAFETY: xem trên; chuỗi là hằng có số 0 ở cuối, thư viện chép lại ngay.
    unsafe { c::gtk_layer_set_namespace(raw, c"voice-bridge".as_ptr()) };
    // SAFETY: xem trên.
    unsafe { c::gtk_layer_set_layer(raw, c::LAYER_OVERLAY) };
    // SAFETY: xem trên.
    unsafe { c::gtk_layer_set_keyboard_mode(raw, c::KEYBOARD_NONE) };
    true
}

/// Bám vào một cạnh, cách nó `margin`. Đổi được cả khi cửa sổ đang hiện. Chỉ gọi khi [`float`] đã trả về `true`.
pub fn stick_to(window: &impl IsA<gtk::Window>, edge: Edge, margin: i32) {
    let window: &gtk::Window = window.upcast_ref();
    let raw = window.to_glib_none().0;
    for (side, chosen) in [
        (c::EDGE_TOP, edge == Edge::Top),
        (c::EDGE_BOTTOM, edge == Edge::Bottom),
    ] {
        // SAFETY: `raw` là cửa sổ GTK còn sống, vì `window` được mượn tới hết hàm, và ta đang ở luồng của GTK, xem `float`.
        unsafe { c::gtk_layer_set_anchor(raw, side, chosen.into()) };
        // SAFETY: xem trên.
        unsafe { c::gtk_layer_set_margin(raw, side, if chosen { margin } else { 0 }) };
    }
}

/// Lớp nổi lấy kích thước từ yêu cầu của GTK, không theo lệnh đổi cỡ cửa sổ thông thường.
pub fn resize(window: &impl IsA<gtk::Window>, width: i32, height: i32) {
    let window: &gtk::Window = window.upcast_ref();
    window.set_size_request(width, height);
    window.resize(1, 1); // GTK chỉ thu nhỏ cửa sổ khi được bảo rõ; nó vẫn không nhỏ hơn yêu cầu ở trên
}
