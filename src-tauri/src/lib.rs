//! Ứng dụng desktop: giữ engine chạy, khay hệ thống, và một cửa sổ để xem trạng thái.
//!
//! Mọi việc nghe, nhận chữ và nói chuyện với trang chat nằm ở `voice-bridge-engine`.

mod commands;
mod overlay;
mod preferences;
mod report;
mod tray;
mod updates;
mod window;

pub use preferences::Preferences;
use report::LogFolder;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use tauri::plugin::TauriPlugin;
use tauri::{App, AppHandle, Builder, Emitter, Manager, RunEvent, Runtime};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};
use tokio::sync::watch;
use updates::NewVersion;
use voice_bridge_engine::client::Client;
use voice_bridge_engine::config::{self, Config};
use voice_bridge_engine::desktop;
use voice_bridge_engine::host::EngineHost;
use voice_bridge_engine::settings::{self, Settings};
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
        commands::talk,
        commands::history_page,
        commands::retry_entry,
        commands::browser_choices,
        commands::profile_picture,
        commands::show_source,
        commands::unblock_microphone,
        commands::microphones,
        commands::quit,
        commands::open_page,
        updates::new_version,
        report::problem_report,
        preferences::preferences,
        preferences::change_preferences,
        preferences::interface_language
    ])
}

/// Đưa trạng thái engine và cài đặt tới giao diện, và lệnh của giao diện tới engine.
pub fn connect_interface<R: Runtime>(
    app: &AppHandle<R>,
    mut views: watch::Receiver<EngineView>,
    client: Client,
    preferences: Preferences,
    logs: PathBuf,
) {
    app.manage(views.clone());
    app.manage(client);
    app.manage(preferences);
    app.manage(NewVersion::default());
    app.manage(LogFolder(logs));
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
    #[cfg(target_os = "linux")]
    overlay::avoid_ghosting();
    let builder = assemble(Builder::default());
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(tauri_nspanel::init());
    let app = builder
        // Windows: mặc định tao đăng ký Raw Input cho bàn phím, và khi đó cửa sổ của ứng dụng đang được chọn thì hook nghe phím nói
        // trong cùng tiến trình không được gọi. Ứng dụng không dùng sự kiện thiết bị nên bỏ hẳn; hệ khác không bị ảnh hưởng.
        .device_event_filter(tauri::DeviceEventFilter::Always)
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
    let settings = settings();
    let system_language = sys_locale::get_locale();
    let language = settings.language.resolve(system_language.as_deref());
    // GNOME không có lớp nổi: khung báo do tiện ích GNOME vẽ, qua thông báo của engine.
    let shell_shows_state = desktop::has_own_indicator();
    let config = Config {
        asks_first: true,
        notify: shell_shows_state,
        ..Config::from_env().with_settings(&settings)
    };
    let client = Client::new(config.endpoint.clone());
    if !shell_shows_state {
        overlay::build(app.handle(), settings.overlay_position)?; // trước engine: phím nói dùng được thì khung nổi cũng phải sẵn sàng
    }
    let (engine, views) = EngineHost::start(config)?;
    app.manage(RunningEngine(Mutex::new(Some(engine))));
    if !shell_shows_state {
        overlay::follow(app.handle(), views.clone());
    }
    let preferences = Preferences::new(config::settings_file(), settings, system_language);
    connect_interface(app.handle(), views, client, preferences, config::log_dir());
    updates::follow(app.handle());
    let start_at_login = preferences::refresh_start_at_login(app.handle());
    tray::build(app, language, start_at_login)?;
    #[cfg(unix)]
    quit_when_told(app.handle());
    if !std::env::args().any(|a| a == HIDDEN) {
        window::show(app.handle())?;
    }
    Ok(())
}

/// Đăng xuất, tắt máy hay `kill`: thoát như khi chọn "Thoát", để đóng micro, trả phím và clipboard lại cho hệ thống.
#[cfg(unix)]
fn quit_when_told(app: &AppHandle) {
    use tokio::signal::unix::{SignalKind, signal};
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let listen =
            |kind| signal(kind).inspect_err(|e| log::warn!("không nghe được lệnh tắt: {e}"));
        let kinds = [
            SignalKind::terminate(),
            SignalKind::interrupt(),
            SignalKind::hangup(),
        ];
        let [Ok(mut stop), Ok(mut interrupt), Ok(mut hang_up)] = kinds.map(listen) else {
            return;
        };
        tokio::select! {
            _ = stop.recv() => {}
            _ = interrupt.recv() => {}
            _ = hang_up.recv() => {}
        }
        app.exit(0);
    });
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
