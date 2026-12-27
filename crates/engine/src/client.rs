//! Hỏi engine đang chạy: gửi một dòng JSON, nhận một dòng JSON.

use crate::config;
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

pub(crate) const MAX_LINE: u64 = 1 << 20;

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
        let request = json!({"op": op, "site": site, "file": file});
        let reply = call(&self.endpoint, &request).await?;
        if reply["type"] == "error" {
            let message = reply["error"].as_str().unwrap_or("lỗi");
            let code = match reply["code"].as_str() {
                Some(code) => ErrorCode::parse(code).unwrap_or(ErrorCode::Internal),
                None => code_from_message(message),
            };
            return Err(Fail::new(code, message));
        }
        Ok(reply)
    }

    pub async fn watch(&self) -> Result<StateStream, ClientError> {
        watch(&self.endpoint).await
    }
}

/// Bản Python dự phòng không gửi mã. Chỉ nhận hai câu mà `release` cần phân biệt; bỏ hàm này khi bỏ bản đó.
fn code_from_message(message: &str) -> ErrorCode {
    if message.contains("không có tiếng nói") {
        ErrorCode::NoSpeech
    } else if message.contains("chưa bắt đầu") {
        ErrorCode::NotRecording
    } else {
        ErrorCode::Internal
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
    BufReader::new((&stream).take(MAX_LINE))
        .read_line(&mut line)
        .await?;
    Ok(serde_json::from_str(&line)?)
}
