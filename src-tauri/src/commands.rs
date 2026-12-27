//! Ranh giới với giao diện: mỗi lệnh ở đây phải có trong `build.rs` và `capabilities/`.

use tauri::State;
use tokio::sync::watch;
use voice_bridge_engine::settings::InterfaceLanguage;
use voice_bridge_engine::state::EngineView;

/// Trạng thái lúc này. Các lần đổi sau đó tới bằng sự kiện `engine-view`.
#[tauri::command]
pub fn engine_view(views: State<'_, watch::Receiver<EngineView>>) -> EngineView {
    views.borrow().clone()
}

#[tauri::command]
pub fn interface_language(language: State<'_, InterfaceLanguage>) -> InterfaceLanguage {
    *language
}
