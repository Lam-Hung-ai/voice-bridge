//! Ranh giới với giao diện: mỗi lệnh ở đây phải có trong `build.rs` và `capabilities/`.

use serde::{Deserialize, Serialize};
use tauri::ipc::Response;
use tauri::{AppHandle, Runtime, State};
use tokio::sync::watch;
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_engine::Fail;
use voice_bridge_engine::browsers::{self, Browser, BrowserId};
use voice_bridge_engine::client::Client;
use voice_bridge_engine::dictation::Command;
use voice_bridge_engine::history::{EntryId, HistoryPage};
use voice_bridge_engine::mic::{self, Microphone};
use voice_bridge_engine::state::EngineView;

/// Trạng thái lúc này. Các lần đổi sau đó tới bằng sự kiện `engine-view`.
#[tauri::command]
pub fn engine_view(views: State<'_, watch::Receiver<EngineView>>) -> EngineView {
    views.borrow().clone()
}

/// Những gì nút trên khung nổi làm được. Nhấn và nhả phím không đi qua giao diện.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TalkAction {
    Cancel,
    Finish,
    Again,
}

/// Giao diện chỉ nhận mã lỗi, không nhận chi tiết.
#[derive(Debug, Serialize)]
pub struct CommandError {
    code: &'static str,
}

impl From<ErrorCode> for CommandError {
    fn from(code: ErrorCode) -> Self {
        Self {
            code: code.as_str(),
        }
    }
}

impl From<Fail> for CommandError {
    fn from(e: Fail) -> Self {
        e.code.into()
    }
}

/// Trả về ngay khi engine nhận lệnh; việc xảy ra sau đó tới bằng sự kiện `engine-view`.
#[tauri::command]
pub async fn talk(action: TalkAction, client: State<'_, Client>) -> Result<(), CommandError> {
    let command = match action {
        TalkAction::Cancel => Command::Cancel,
        TalkAction::Finish => Command::Finish,
        TalkAction::Again => Command::Again,
    };
    Ok(client.talk(command).await?)
}

/// Các câu đã nói, mới nhất trước. `before`: câu cuối của trang trước.
#[tauri::command]
pub async fn history_page(
    before: Option<EntryId>,
    client: State<'_, Client>,
) -> Result<HistoryPage, CommandError> {
    Ok(client.history(before).await?)
}

/// Xong là khi câu đó đã có chữ, hoặc hỏng hẳn. Chữ mới nằm trong lịch sử, không dán đi đâu.
#[tauri::command]
pub async fn retry_entry(entry: EntryId, client: State<'_, Client>) -> Result<(), CommandError> {
    client.retry_entry(entry, None).await?;
    Ok(())
}

/// Trình duyệt và tài khoản đang có trên máy. Chỉ có tên và màu, không có gì khác của chúng.
#[tauri::command]
pub async fn browser_choices() -> Result<Vec<Browser>, CommandError> {
    let found = tauri::async_runtime::spawn_blocking(browsers::installed).await;
    found.map_err(|e| {
        log::error!("việc tìm trình duyệt bị ngắt: {e}");
        ErrorCode::Internal.into()
    })
}

/// Ảnh đại diện (PNG) của một profile, trả thẳng byte chứ không qua JSON. Rỗng là không có.
/// Giao diện chỉ nêu được trình duyệt và tên thư mục; đường dẫn do phía này tự tìm.
#[tauri::command]
pub async fn profile_picture(
    browser: BrowserId,
    profile: String,
) -> Result<Response, CommandError> {
    let found = tauri::async_runtime::spawn_blocking(move || {
        browsers::picture(&browsers::installed(), browser, &profile).unwrap_or_default()
    });
    found.await.map(Response::new).map_err(|e| {
        log::error!("việc đọc ảnh đại diện bị ngắt: {e}");
        ErrorCode::Internal.into()
    })
}

/// Tắt hẳn ứng dụng. Có màn hình làm việc không có khay, nên ở đó đây là cách duy nhất.
#[tauri::command]
pub fn quit<R: Runtime>(app: AppHandle<R>) {
    app.exit(0);
}

/// Trang của dự án mở được từ ứng dụng. Giao diện chỉ gọi tên, không đưa được địa chỉ.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WebPage {
    NewVersion,
    ReportProblem,
}

/// Mở trong trình duyệt mặc định của người dùng.
#[tauri::command]
pub async fn open_page(page: WebPage) -> Result<(), CommandError> {
    let address = match page {
        WebPage::NewVersion => concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest"),
        WebPage::ReportProblem => concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new"),
    };
    open::that_detached(address).map_err(|e| {
        log::warn!("không mở được trình duyệt: {e}");
        ErrorCode::DesktopFailed.into()
    })
}

/// Micro đang cắm. Chỉ xem danh sách, không mở cái nào.
#[tauri::command]
pub async fn microphones() -> Result<Vec<Microphone>, CommandError> {
    Ok(mic::list().await?)
}

/// Người dùng bấm "Cho phép micro" cho một trang mà trình duyệt đang chặn.
#[tauri::command]
pub async fn unblock_microphone(
    host: String,
    client: State<'_, Client>,
) -> Result<(), CommandError> {
    Ok(client.unblock_microphone(&host).await?)
}

/// Đưa cửa sổ của một nguồn đã chọn ra để đăng nhập. Đăng nhập xong thì engine tự ẩn nó.
#[tauri::command]
pub async fn show_source(host: String, client: State<'_, Client>) -> Result<(), CommandError> {
    Ok(client.show_source(&host).await?)
}
