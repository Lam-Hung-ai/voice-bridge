//! Khung nổi: hiện khi engine có gì cần nói, **không bao giờ nhận bàn phím hay làm đổi cửa sổ đang dùng**.
//!
//! Engine quyết định hiện gì (`Overlay`), giao diện vẽ, tệp này lo cửa sổ. WebView được dựng sẵn và ẩn đi: dựng lúc nhấn phím thì
//! mất vài trăm ms, mà khung phải hiện ngay.

use std::sync::{Mutex, PoisonError};
use tauri::{AppHandle, Manager, Runtime, WebviewWindow, WebviewWindowBuilder};
use tokio::sync::watch;
use voice_bridge_engine::settings::OverlayPosition;
use voice_bridge_engine::state::{EngineView, Overlay};

const LABEL: &str = "overlay";
/// Cách cạnh màn hình.
const MARGIN: i32 = 40;

/// Cửa sổ to đúng bằng phần nhìn thấy, vì phần trong suốt vẫn chặn chuột của ứng dụng bên dưới.
fn size_of(overlay: &Overlay) -> Option<(i32, i32)> {
    Some(match overlay {
        Overlay::Hidden => return None,
        Overlay::Listening { hands_free: false } => (150, 44),
        Overlay::Listening { hands_free: true } => (230, 44),
        Overlay::Processing | Overlay::OpeningPage { .. } => (250, 44),
        Overlay::Cancelled => (220, 44),
        Overlay::Interrupted => (390, 44),
        Overlay::Failed { .. } => (480, 64), // câu báo lỗi có thể dài hai dòng
        Overlay::Notice { .. } => (290, 44),
    })
}

/// Chỗ người dùng chọn. Đọc lại mỗi lần khung hiện ra.
struct Placed(Mutex<OverlayPosition>);

/// Gọi trên luồng chính, trước khi có lượt nói nào.
pub fn build(app: &AppHandle, position: OverlayPosition) -> tauri::Result<()> {
    app.manage(Placed(Mutex::new(position)));
    let windows = &app.config().app.windows;
    let config = windows.iter().find(|w| w.label == LABEL);
    let config = config.ok_or(tauri::Error::WindowNotFound)?;
    let window = WebviewWindowBuilder::from_config(app, config)?.build()?;
    platform::prepare(&window)
}

/// Có tác dụng từ lần hiện sau.
pub fn place<R: Runtime>(app: &AppHandle<R>, position: OverlayPosition) {
    if let Some(placed) = app.try_state::<Placed>() {
        *placed.0.lock().unwrap_or_else(PoisonError::into_inner) = position;
    }
}

/// Theo trạng thái engine suốt đời ứng dụng.
pub fn follow(app: &AppHandle, mut views: watch::Receiver<EngineView>) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut shown = Overlay::Hidden;
        loop {
            let now = match &*views.borrow_and_update() {
                EngineView::Running { state } => state.overlay.clone(),
                EngineView::Starting | EngineView::Stopped { .. } => Overlay::Hidden,
            };
            if now != shown {
                shown = now;
                let (size, handle) = (size_of(&shown), app.clone());
                let place = move || {
                    if let Err(e) = show(&handle, size) {
                        log::error!("không hiện được khung nổi: {e}");
                    }
                };
                if let Err(e) = app.run_on_main_thread(place) {
                    log::warn!("ứng dụng đang tắt, bỏ qua khung nổi: {e}");
                }
            }
            if views.changed().await.is_err() {
                return;
            }
        }
    });
}

fn show(app: &AppHandle, size: Option<(i32, i32)>) -> tauri::Result<()> {
    let window = app.get_webview_window(LABEL);
    let window = window.ok_or(tauri::Error::WindowNotFound)?;
    match size {
        Some(size) => {
            let placed = app.state::<Placed>();
            let position = *placed.0.lock().unwrap_or_else(PoisonError::into_inner);
            platform::show(&window, size, position)
        }
        None => window.hide(),
    }
}

/// Wayland: lớp nổi (layer-shell). Hyprland tự đặt nó ở màn hình đang dùng.
#[cfg(target_os = "linux")]
mod platform {
    use super::{MARGIN, OverlayPosition, WebviewWindow};
    use std::os::unix::process::CommandExt;
    use std::process::Command;
    use voice_bridge_native::layer_shell::{self, Edge};

    /// Người dùng card NVIDIA hay đặt biến này để WebKit khỏi hỏng. Từ WebKitGTK 2.54 nó làm cửa sổ trong suốt chỉ còn phần vừa đổi.
    const GHOSTING: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
    /// Tránh được đúng những lỗi đó mà vẫn vẽ đủ khung hình; có từ WebKitGTK 2.44.
    const WHOLE_FRAMES: &str = "WEBKIT_DMABUF_RENDERER_FORCE_SHM";

    /// WebKit đọc biến môi trường lúc nó khởi động, còn đổi biến của một tiến trình đang chạy thì không an toàn, nên chạy lại từ đầu.
    /// Phải gọi trước mọi thứ khác.
    pub fn avoid_ghosting() {
        let version = tauri::webview_version().unwrap_or_default();
        if std::env::var_os(GHOSTING).is_none() || !repaints_only_damage(&version) {
            return;
        }
        let Ok(this) = std::env::current_exe() else {
            return;
        };
        let failed = Command::new(this)
            .args(std::env::args_os().skip(1))
            .env_remove(GHOSTING)
            .env(WHOLE_FRAMES, "1")
            .exec();
        eprintln!("không chạy lại được với bộ vẽ khác, khung nổi có thể bị mờ: {failed}");
    }

    fn repaints_only_damage(version: &str) -> bool {
        let mut parts = version.split('.').map(|part| part.parse().unwrap_or(0));
        let version = (parts.next().unwrap_or(0), parts.next().unwrap_or(0));
        version >= (2_u32, 54_u32)
    }

    #[test]
    fn only_versions_that_ghost_are_restarted() {
        for (version, ghosts) in [
            ("2.54.3", true),
            ("2.60", true),
            ("3.0.0", true),
            ("2.52.9", false),
            ("", false),
            ("lạ", false),
        ] {
            assert_eq!(repaints_only_damage(version), ghosts, "{version}");
        }
    }

    pub fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
        if !layer_shell::float(&window.gtk_window()?) {
            log::warn!("màn hình làm việc này không có layer-shell: khung nổi có thể giành focus");
        }
        Ok(())
    }

    pub fn show(
        window: &WebviewWindow,
        (width, height): (i32, i32),
        position: OverlayPosition,
    ) -> tauri::Result<()> {
        let gtk = window.gtk_window()?;
        let edge = match position {
            OverlayPosition::Top => Edge::Top,
            OverlayPosition::Bottom => Edge::Bottom,
        };
        layer_shell::stick_to(&gtk, edge, MARGIN);
        layer_shell::resize(&gtk, width, height);
        window.show()
    }
}

#[cfg(target_os = "linux")]
pub use platform::avoid_ghosting;

/// Windows, macOS: cửa sổ luôn trên cùng, tự tính chỗ. Chưa ai chạy thử.
#[cfg(not(target_os = "linux"))]
mod platform {
    use super::{MARGIN, OverlayPosition, WebviewWindow};
    use tauri::{LogicalPosition, LogicalSize, Monitor};

    #[cfg(not(target_os = "macos"))]
    pub fn prepare(_: &WebviewWindow) -> tauri::Result<()> {
        Ok(()) // `focusable: false` trong cấu hình đã là WS_EX_NOACTIVATE
    }

    /// Cửa sổ thường trên macOS: bấm nút là ứng dụng của ta nhảy lên trước. Bảng nổi thì không.
    #[cfg(target_os = "macos")]
    pub fn prepare(window: &WebviewWindow) -> tauri::Result<()> {
        use tauri_nspanel::{CollectionBehavior, PanelLevel, StyleMask, WebviewWindowExt};
        let panel = window.to_panel::<OverlayPanel>()?;
        panel.set_level(PanelLevel::Status.value());
        panel.set_hides_on_deactivate(false);
        panel.set_collection_behavior(
            CollectionBehavior::new()
                .can_join_all_spaces()
                .full_screen_auxiliary()
                .value(),
        );
        let style = StyleMask::empty().borderless().nonactivating_panel();
        if let Err(e) = panel.set_style_mask(style.value()) {
            log::warn!("khung nổi có thể giành focus: {e}");
        }
        Ok(())
    }

    pub fn show(
        window: &WebviewWindow,
        (width, height): (i32, i32),
        position: OverlayPosition,
    ) -> tauri::Result<()> {
        let (width, height) = (f64::from(width), f64::from(height));
        window.set_size(LogicalSize::new(width, height))?;
        if let Some(monitor) = current_monitor(window)? {
            let scale = monitor.scale_factor();
            let area = monitor.work_area(); // trừ thanh tác vụ và Dock
            let origin = area.position.to_logical::<f64>(scale);
            let size = area.size.to_logical::<f64>(scale);
            let x = origin.x + (size.width - width) / 2.0;
            let y = match position {
                OverlayPosition::Top => origin.y + f64::from(MARGIN),
                OverlayPosition::Bottom => origin.y + size.height - height - f64::from(MARGIN),
            };
            window.set_position(LogicalPosition::new(x, y))?;
        }
        #[cfg(target_os = "macos")]
        {
            use tauri::Manager;
            use tauri_nspanel::ManagerExt;
            if let Ok(panel) = window.app_handle().get_webview_panel(super::LABEL) {
                panel.show();
                return Ok(());
            }
        }
        window.show()
    }

    /// Màn hình có con trỏ chuột: gần đúng nhất với nơi người dùng đang nhìn.
    fn current_monitor(window: &WebviewWindow) -> tauri::Result<Option<Monitor>> {
        let pointer = window.cursor_position()?;
        match window.monitor_from_point(pointer.x, pointer.y)? {
            Some(monitor) => Ok(Some(monitor)),
            None => window.primary_monitor(),
        }
    }

    #[cfg(target_os = "macos")]
    tauri_nspanel::tauri_panel! {
        panel!(OverlayPanel {
            config: {
                can_become_key_window: false,
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use voice_bridge_engine::state::Notice;

    /// Đang thu mà không có khung nổi là micro mở mà người dùng không biết.
    #[test]
    fn everything_but_hidden_is_visible() {
        assert_eq!(size_of(&Overlay::Hidden), None);
        for overlay in [
            Overlay::Listening { hands_free: false },
            Overlay::Listening { hands_free: true },
            Overlay::Processing,
            Overlay::OpeningPage {
                host: String::new(),
            },
            Overlay::Cancelled,
            Overlay::Failed {
                code: String::new(),
                can_retry: true,
            },
            Overlay::Notice {
                notice: Notice::Copied,
            },
        ] {
            assert!(size_of(&overlay).is_some(), "{overlay:?}");
        }
    }
}
