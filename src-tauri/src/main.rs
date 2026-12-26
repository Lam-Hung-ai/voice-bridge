// Không mở thêm cửa sổ dòng lệnh trên Windows ở bản phát hành.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> tauri::Result<()> {
    voice_bridge_lib::run()
}
