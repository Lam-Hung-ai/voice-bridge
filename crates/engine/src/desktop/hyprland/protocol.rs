//! Giao thức `hyprland_global_shortcuts_v1`, sinh từ tệp gốc của Hyprland (BSD-3-Clause, ghi trong chính tệp đó).
//! Thư viện có sẵn trên crates.io theo giấy phép LGPL nên không dùng được.

#![allow(unused_imports, clippy::all, reason = "mã sinh tự động, sửa ở tệp XML")]

use wayland_client;
use wayland_client::protocol::*;

mod __interfaces {
    use wayland_client::protocol::__interfaces::*;
    wayland_scanner::generate_interfaces!("protocols/hyprland-global-shortcuts-v1.xml");
}
use self::__interfaces::*;
wayland_scanner::generate_client_code!("protocols/hyprland-global-shortcuts-v1.xml");
