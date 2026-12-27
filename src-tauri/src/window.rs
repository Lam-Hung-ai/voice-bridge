//! Cửa sổ chính. Đóng là hủy hẳn, để lúc chạy ngầm không giữ một trình duyệt trong bộ nhớ.

use tauri::{AppHandle, Manager, WebviewWindowBuilder};

const MAIN: &str = "main";

/// Hiện cửa sổ từ một event handler. Trên Windows, tạo cửa sổ ngay trong đó thì ứng dụng treo, nên phải tách ra.
pub fn open(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = show(&app) {
            log::error!("không mở được cửa sổ: {e}");
        }
    });
}

pub fn show(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MAIN) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let windows = &app.config().app.windows;
    let config = windows.iter().find(|w| w.label == MAIN);
    let config = config.ok_or(tauri::Error::WindowNotFound)?;
    WebviewWindowBuilder::from_config(app, config)?.build()?;
    Ok(())
}
