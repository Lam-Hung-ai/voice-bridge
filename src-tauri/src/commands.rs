//! Ranh giới với giao diện: mỗi lệnh ở đây phải có trong `build.rs` và `capabilities/`.

use crate::error::PublicError;
use crate::server::{ServerSocket, ServerStatus};
use tauri::State;

#[tauri::command]
pub async fn server_status(server: State<'_, ServerSocket>) -> Result<ServerStatus, PublicError> {
    Ok(server.status().await?)
}
