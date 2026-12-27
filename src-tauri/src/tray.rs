//! Biểu tượng ở khay hệ thống: mở cửa sổ, chạy cùng máy, thoát.

use crate::{preferences, window};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Manager, Wry};
use voice_bridge_engine::client::Client;
use voice_bridge_engine::dictation::Command;
use voice_bridge_engine::settings::InterfaceLanguage;

struct Labels {
    talk: &'static str,
    open: &'static str,
    start_at_login: &'static str,
    quit: &'static str,
}

fn labels(language: InterfaceLanguage) -> Labels {
    match language {
        InterfaceLanguage::Vi => Labels {
            talk: "Nói rảnh tay / Dừng",
            open: "Mở Voice bridge",
            start_at_login: "Khởi động cùng máy",
            quit: "Thoát",
        },
        InterfaceLanguage::En => Labels {
            talk: "Talk hands-free / Stop",
            open: "Open Voice bridge",
            start_at_login: "Start at login",
            quit: "Quit",
        },
    }
}

/// Các mục phải đổi theo cài đặt.
pub struct TrayMenu {
    talk: MenuItem<Wry>,
    open: MenuItem<Wry>,
    start_at_login: CheckMenuItem<Wry>,
    quit: MenuItem<Wry>,
}

impl TrayMenu {
    pub fn update(&self, language: InterfaceLanguage, start_at_login: bool) -> tauri::Result<()> {
        let text = labels(language);
        self.talk.set_text(text.talk)?;
        self.open.set_text(text.open)?;
        self.quit.set_text(text.quit)?;
        self.start_at_login.set_text(text.start_at_login)?;
        self.start_at_login.set_checked(start_at_login)
    }
}

pub fn build(app: &App, language: InterfaceLanguage, start_at_login: bool) -> tauri::Result<()> {
    let text = labels(language);
    let no_key = None::<&str>;
    // Đường dự phòng khi phím không dùng được: bị ứng dụng khác chiếm, hoặc macOS chặn vì đang mở ô mật khẩu.
    let talk = MenuItem::with_id(app, "talk", text.talk, true, no_key)?;
    let open = MenuItem::with_id(app, "open", text.open, true, no_key)?;
    let quit = MenuItem::with_id(app, "quit", text.quit, true, no_key)?;
    let at_login = CheckMenuItem::with_id(
        app,
        "start-at-login",
        text.start_at_login,
        true,
        start_at_login,
        no_key,
    )?;
    let line = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&talk, &open, &at_login, &line, &quit])?;

    let mut tray = TrayIconBuilder::new()
        .tooltip("Voice bridge")
        .menu(&menu)
        // Theo thói quen từng hệ: Windows bấm trái là mở ứng dụng, macOS là mở menu. Linux luôn mở menu.
        .show_menu_on_left_click(!cfg!(windows))
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "talk" => toggle_talking(app),
            "open" => window::open(app),
            "quit" => app.exit(0),
            "start-at-login" => preferences::toggle_start_at_login(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if cfg!(windows)
                && let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
            {
                window::open(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    app.manage(TrayMenu {
        talk,
        open,
        start_at_login: at_login,
        quit,
    });
    Ok(())
}

fn toggle_talking(app: &AppHandle) {
    let client = app.state::<Client>().inner().clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = client.talk(Command::Toggle).await {
            log::warn!("chưa bật được nói rảnh tay: {e}");
        }
    });
}
