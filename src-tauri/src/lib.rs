//! Ứng dụng desktop: giữ engine chạy, khay hệ thống, và một cửa sổ để xem trạng thái.
//!
//! Mọi việc nghe, nhận chữ và nói chuyện với trang chat nằm ở `voice-bridge-engine`.

mod commands;
mod tray;
mod window;

use std::sync::{Mutex, PoisonError};
use tauri::plugin::TauriPlugin;
use tauri::{App, AppHandle, Builder, Emitter, Manager, RunEvent, Runtime};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};
use tokio::sync::watch;
use voice_bridge_engine::config::{self, Config};
use voice_bridge_engine::host::EngineHost;
use voice_bridge_engine::settings::{self, InterfaceLanguage, Settings};
use voice_bridge_engine::state::EngineView;

/// Khởi động cùng máy thì không hiện cửa sổ.
const HIDDEN: &str = "--hidden";
/// Sự kiện gửi cho giao diện; dữ liệu giống lệnh `engine_view`.
const ENGINE_VIEW: &str = "engine-view";

struct RunningEngine(Mutex<Option<EngineHost>>);

/// Các lệnh cho giao diện. Tách khỏi [`run`] để bài thử dùng đúng cách lắp này với cửa sổ giả.
pub fn assemble<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        commands::engine_view,
        commands::interface_language
    ])
}

/// Đưa trạng thái engine và ngôn ngữ tới giao diện.
pub fn connect_interface<R: Runtime>(
    app: &AppHandle<R>,
    mut views: watch::Receiver<EngineView>,
    language: InterfaceLanguage,
) {
    app.manage(views.clone());
    app.manage(language);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        while views.changed().await.is_ok() {
            let view = views.borrow_and_update().clone();
            if let Err(e) = app.emit(ENGINE_VIEW, view) {
                log::warn!("không gửi được trạng thái tới giao diện: {e}");
            }
        }
    });
}

pub fn run() -> tauri::Result<()> {
    let app = assemble(Builder::default())
        // Phải đứng đầu: bản mở sau dừng ngay tại đây, chưa kịp đụng tới gì khác.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::open(app);
        }))
        .plugin(log_to_file())
        .plugin(tauri_plugin_autostart::Builder::new().arg(HIDDEN).build())
        .setup(|app| Ok(start(app)?))
        .build(tauri::generate_context!())?;
    app.run(|app, event| match event {
        // Đóng cửa sổ cuối cùng: vẫn nghe phím. Chọn "Thoát" ở khay thì có mã và được thoát.
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::Exit => stop_engine(app),
        #[cfg(target_os = "macos")] // bấm biểu tượng ở Dock; hệ khác không có sự kiện này
        RunEvent::Reopen { .. } => window::open(app),
        _ => {}
    });
    Ok(())
}

fn start(app: &App) -> tauri::Result<()> {
    let language = settings()
        .language
        .resolve(sys_locale::get_locale().as_deref());
    let (engine, views) = EngineHost::start(Config::from_env(), config::sites_to_open())?;
    app.manage(RunningEngine(Mutex::new(Some(engine))));
    connect_interface(app.handle(), views, language);
    tray::build(app, language)?;
    if !std::env::args().any(|a| a == HIDDEN) {
        window::show(app.handle())?;
    }
    Ok(())
}

/// Không đọc được cài đặt thì vẫn phải chạy.
fn settings() -> Settings {
    match settings::load(&config::settings_file()) {
        Ok(loaded) => {
            if let Some(copy) = loaded.broken_copy {
                log::warn!("tệp cài đặt hỏng, đã giữ lại ở {}", copy.display());
            }
            loaded.settings
        }
        Err(e) => {
            log::warn!("không đọc được cài đặt, dùng mặc định: {e}");
            Settings::default()
        }
    }
}

fn stop_engine(app: &AppHandle) {
    let running = app.state::<RunningEngine>();
    let engine = running
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    if let Some(engine) = engine {
        engine.stop();
    }
}

/// Tối đa 4 tệp, mỗi tệp 1 MB. Mức `trace` của engine có thể chứa nội dung nói nên không bao giờ được ghi.
fn log_to_file() -> TauriPlugin<tauri::Wry> {
    let file = TargetKind::Folder {
        path: config::log_dir(),
        file_name: Some("voice-bridge".into()),
    };
    let ours = log::LevelFilter::Info;
    tauri_plugin_log::Builder::new()
        .targets([Target::new(file), Target::new(TargetKind::Stderr)])
        .level(log::LevelFilter::Warn)
        .level_for("voice_bridge_engine", ours)
        .level_for("voice_bridge_lib", ours)
        .max_file_size(1_000_000)
        .rotation_strategy(RotationStrategy::KeepSome(3))
        .build()
}
