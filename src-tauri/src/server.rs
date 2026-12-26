//! Hỏi trạng thái server và đổi sang dạng giao diện cần.

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;
use thiserror::Error;
use tokio::time::timeout;
use voice_bridge_engine::client::{ClientError, call};
use voice_bridge_engine::config;

const TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("the server did not answer in time")]
    Timeout,
    #[error(transparent)]
    Client(#[from] ClientError),
    #[error("the server sent an unexpected reply")]
    BadReply(#[from] serde_json::Error),
}

/// Trả lời của lệnh `status`, đúng tên trường mà engine gửi.
#[derive(Deserialize)]
struct StatusReply {
    tien_ich: bool,
    tab: BTreeMap<String, Tab>,
    dang_thu: bool,
    dang_xu_ly: bool,
}

#[derive(Deserialize)]
struct Tab {
    /// Trang có ô nhập.
    ready: Option<bool>,
    /// Nhãn nút đọc chính tả; không có khi trang chưa đăng nhập hoặc đổi giao diện.
    start: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerStatus {
    extension_connected: bool,
    recording: bool,
    processing: bool,
    sources: Vec<Source>,
}

#[derive(Debug, Serialize)]
pub struct Source {
    host: String,
    state: SourceState,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceState {
    Ready,
    NoDictation,
}

impl From<StatusReply> for ServerStatus {
    fn from(r: StatusReply) -> Self {
        let source = |(host, tab): (String, Tab)| {
            let usable = tab.ready == Some(true) && tab.start.is_some_and(|s| !s.is_empty());
            let state = if usable {
                SourceState::Ready
            } else {
                SourceState::NoDictation
            };
            Source { host, state }
        };
        Self {
            extension_connected: r.tien_ich,
            recording: r.dang_thu,
            processing: r.dang_xu_ly,
            sources: r.tab.into_iter().map(source).collect(),
        }
    }
}

/// Nơi server đang nghe.
pub struct ServerSocket(PathBuf);

impl ServerSocket {
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    pub fn from_env() -> Self {
        Self(config::endpoint())
    }

    pub async fn status(&self) -> Result<ServerStatus, ServerError> {
        let reply = timeout(TIMEOUT, call(&self.0, &json!({"op": "status"})))
            .await
            .map_err(|_| ServerError::Timeout)??;
        Ok(serde_json::from_value::<StatusReply>(reply)?.into())
    }
}
