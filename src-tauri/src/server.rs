//! Nói chuyện với `daemon.py` qua Unix socket: gửi một dòng JSON, nhận một dòng JSON.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::env;
use std::io;
use std::path::PathBuf;
use std::time::Duration;
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::time::timeout;

const TIMEOUT: Duration = Duration::from_secs(2);
const MAX_REPLY: u64 = 1 << 20; // bằng giới hạn phía daemon.py

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("cannot connect to the server socket")]
    NotRunning(#[source] io::Error),
    #[error("the server did not answer in time")]
    Timeout,
    #[error("the connection to the server broke")]
    Io(#[from] io::Error),
    #[error("the server sent an unexpected reply")]
    BadReply(#[from] serde_json::Error),
}

/// Trả lời của lệnh `status`, đúng tên trường trong `daemon.py`.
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

/// Đường dẫn socket của server.
pub struct ServerSocket(PathBuf);

impl ServerSocket {
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    /// Cùng quy tắc với `daemon.py`: `WEBSTT_SOCK`, không có thì `$XDG_RUNTIME_DIR/webstt.sock`.
    pub fn from_env() -> Self {
        let set = |name| env::var_os(name).filter(|v| !v.is_empty());
        Self(set("WEBSTT_SOCK").map_or_else(
            || PathBuf::from(set("XDG_RUNTIME_DIR").unwrap_or("/tmp".into())).join("webstt.sock"),
            PathBuf::from,
        ))
    }

    pub async fn status(&self) -> Result<ServerStatus, ServerError> {
        let line = timeout(TIMEOUT, self.ask(r#"{"op":"status"}"#))
            .await
            .map_err(|_| ServerError::Timeout)??;
        Ok(serde_json::from_str::<StatusReply>(&line)?.into())
    }

    async fn ask(&self, request: &str) -> Result<String, ServerError> {
        let mut stream = UnixStream::connect(&self.0)
            .await
            .map_err(ServerError::NotRunning)?;
        stream.write_all(format!("{request}\n").as_bytes()).await?;
        let mut line = String::new();
        BufReader::new(stream.take(MAX_REPLY))
            .read_line(&mut line)
            .await?;
        Ok(line)
    }
}
