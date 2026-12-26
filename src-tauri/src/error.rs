//! Lỗi gửi cho giao diện: mã cố định để xử lý, câu ngắn để hiện cho người dùng, không kèm chi tiết bên trong.

use crate::server::ServerError;
use serde::Serialize;
use voice_bridge_engine::client::ClientError;

#[derive(Debug, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    ServerNotRunning,
    ServerTimeout,
    BadReply,
}

#[derive(Debug, Serialize)]
pub struct PublicError {
    code: ErrorCode,
    message: &'static str,
}

impl From<ServerError> for PublicError {
    fn from(e: ServerError) -> Self {
        let (code, message) = match e {
            ServerError::Client(ClientError::NotRunning(_)) => (
                ErrorCode::ServerNotRunning,
                "Server chưa chạy. Mở bằng ./start.sh",
            ),
            ServerError::Timeout => (ErrorCode::ServerTimeout, "Server không trả lời"),
            ServerError::Client(_) | ServerError::BadReply(_) => (
                ErrorCode::BadReply,
                "Server trả lời sai định dạng, có thể khác phiên bản",
            ),
        };
        Self { code, message }
    }
}
