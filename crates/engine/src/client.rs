//! Hỏi engine đang chạy: gửi một dòng JSON, nhận một dòng JSON.

use crate::config;
use crate::dictation::Command;
use crate::history::{EntryId, HistoryPage};
use crate::state::EngineState;
use crate::turn::Fail;
use interprocess::local_socket::tokio::{Stream, prelude::*};
use interprocess::local_socket::{GenericFilePath, Name};
use serde_json::{Value, json};
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use voice_bridge_core::error_code::ErrorCode;

/// Một dòng lệnh hoặc một trạng thái.
pub(crate) const MAX_LINE: u64 = 1 << 20;
/// Một câu trả lời. Dài nhất là trang lịch sử có bản nháp, mà bản nháp không thể dài hơn tin WebSocket đã chở nó: 64 MB.
const MAX_REPLY: u64 = 128 << 20;

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("engine is not running")]
    NotRunning(#[source] io::Error),
    #[error("connection to the engine broke")]
    Io(#[from] io::Error),
    #[error("engine sent an unexpected reply")]
    BadReply(#[from] serde_json::Error),
}

pub(crate) fn name(endpoint: &Path) -> io::Result<Name<'_>> {
    endpoint.to_fs_name::<GenericFilePath>()
}

/// Trạng thái engine, từng bản một, tới khi engine tắt.
pub struct StateStream(BufReader<Stream>);

pub async fn watch(endpoint: &Path) -> Result<StateStream, ClientError> {
    let mut stream = Stream::connect(name(endpoint)?)
        .await
        .map_err(ClientError::NotRunning)?;
    stream.write_all(b"{\"op\":\"watch\"}\n").await?;
    Ok(StateStream(BufReader::new(stream)))
}

impl StateStream {
    /// `None`: engine đã tắt.
    pub async fn next(&mut self) -> Result<Option<EngineState>, ClientError> {
        let mut line = String::new();
        if (&mut self.0).take(MAX_LINE).read_line(&mut line).await? == 0 {
            return Ok(None);
        }
        Ok(Some(serde_json::from_str(&line)?))
    }
}

/// Bên gọi engine: dòng lệnh, giao diện.
#[derive(Debug, Clone)]
pub struct Client {
    endpoint: PathBuf,
}

impl Client {
    pub fn new(endpoint: PathBuf) -> Self {
        Self { endpoint }
    }

    pub fn from_env() -> Self {
        Self::new(config::endpoint())
    }

    /// Gửi một lệnh. Engine trả lỗi thì thành `Err` với đúng mã và câu đó.
    pub async fn ask(
        &self,
        op: &str,
        site: Option<&str>,
        file: Option<&str>,
    ) -> Result<Value, Fail> {
        self.send(&json!({"op": op, "site": site, "file": file}))
            .await
    }

    /// Phím và nút: engine nhận lệnh rồi trả lời ngay.
    pub async fn talk(&self, command: Command) -> Result<(), Fail> {
        let request = json!({"op": "talk", "action": command.name()});
        self.send(&request).await.map(drop)
    }

    /// Tệp cài đặt vừa đổi: engine đang chạy đọc lại và dùng ngay.
    pub async fn apply_settings(&self) -> Result<(), Fail> {
        self.send(&json!({"op": "applySettings"})).await.map(drop)
    }

    /// Đưa cửa sổ của một nguồn ra để người dùng đăng nhập.
    pub async fn show_source(&self, host: &str) -> Result<(), Fail> {
        self.ask("showSource", Some(host), None).await.map(drop)
    }

    /// Người dùng cho phép lại micro của một trang mà trình duyệt đang chặn.
    pub async fn unblock_microphone(&self, host: &str) -> Result<(), Fail> {
        let done = self.ask("unblockMicrophone", Some(host), None).await;
        done.map(drop)
    }

    /// Một trang lịch sử, mới nhất trước. `before`: câu cuối của trang trước.
    pub async fn history(&self, before: Option<EntryId>) -> Result<HistoryPage, Fail> {
        let request = json!({"op": "history", "before": before});
        let page = serde_json::from_value(self.send(&request).await?);
        Ok(page.map_err(ClientError::from)?)
    }

    /// Nhận dạng lại một câu trong lịch sử. Xong là khi câu đó đã có chữ, hoặc hỏng hẳn.
    pub async fn retry_entry(&self, entry: EntryId, site: Option<&str>) -> Result<Value, Fail> {
        let request = json!({"op": "retryEntry", "entry": entry, "site": site});
        self.send(&request).await
    }

    async fn send(&self, request: &Value) -> Result<Value, Fail> {
        let reply = call(&self.endpoint, request).await?;
        if reply["type"] == "error" {
            let message = reply["error"].as_str().unwrap_or("lỗi");
            let code = reply["code"].as_str().and_then(ErrorCode::parse);
            return Err(Fail::new(code.unwrap_or(ErrorCode::Internal), message));
        }
        Ok(reply)
    }

    pub async fn watch(&self) -> Result<StateStream, ClientError> {
        watch(&self.endpoint).await
    }
}

impl From<ClientError> for Fail {
    fn from(e: ClientError) -> Self {
        match e {
            ClientError::NotRunning(_) => {
                Self::new(ErrorCode::EngineNotRunning, "engine chưa chạy: vbctl serve")
            }
            ClientError::Io(_) | ClientError::BadReply(_) => {
                Self::new(ErrorCode::EngineUnreachable, "engine đã tắt giữa chừng")
            }
        }
    }
}

pub async fn call(endpoint: &Path, request: &Value) -> Result<Value, ClientError> {
    let stream = Stream::connect(name(endpoint)?)
        .await
        .map_err(ClientError::NotRunning)?;
    (&stream)
        .write_all(format!("{request}\n").as_bytes())
        .await?;
    let mut line = String::new();
    BufReader::new((&stream).take(MAX_REPLY))
        .read_line(&mut line)
        .await?;
    Ok(serde_json::from_str(&line)?)
}
