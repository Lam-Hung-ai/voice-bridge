//! Hỏi engine đang chạy: gửi một dòng JSON, nhận một dòng JSON.

use crate::state::EngineState;
use interprocess::local_socket::tokio::{Stream, prelude::*};
use interprocess::local_socket::{GenericFilePath, Name};
use serde_json::Value;
use std::io;
use std::path::Path;
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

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
