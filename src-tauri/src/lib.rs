//! Vỏ desktop của webstt. Phần nghe và nhận dạng vẫn do `daemon.py` làm; ở đây chỉ hỏi và hiển thị.

mod commands;
mod error;
pub mod server;

use server::ServerSocket;
use tauri::{Builder, Runtime};

/// Lắp ứng dụng. Tách khỏi [`run`] để bài thử dùng đúng cách lắp này với cửa sổ giả.
pub fn assemble<R: Runtime>(builder: Builder<R>, socket: ServerSocket) -> Builder<R> {
    builder
        .manage(socket)
        .invoke_handler(tauri::generate_handler![commands::server_status])
}

pub fn run() -> tauri::Result<()> {
    assemble(Builder::default(), ServerSocket::from_env()).run(tauri::generate_context!())
}
