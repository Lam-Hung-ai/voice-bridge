//! Engine thật ở một chỗ riêng: socket, cổng và thư mục dữ liệu không đụng tới bản đang dùng trên máy.

use futures_util::SinkExt;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::time::{sleep, timeout};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use voice_bridge_engine::client::{ClientError, StateStream, call, watch};
use voice_bridge_engine::config::Config;
use voice_bridge_engine::serve;
use voice_bridge_engine::state::EngineState;

/// Mã ghép cặp của trang claude.ai, như thể engine đã mở nó.
pub const TOKEN: &str = "mã thử";

pub struct Bench {
    pub config: Config,
    _dir: tempfile::TempDir,
}

impl Bench {
    pub async fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        // Hỏi hệ điều hành một cổng trống rồi trả lại ngay cho engine dùng.
        let free = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = free.local_addr().unwrap().port();
        let endpoint = if cfg!(windows) {
            PathBuf::from(format!(r"\\.\pipe\voice-bridge-test-{port}"))
        } else {
            dir.path().join("engine.sock")
        };
        let config = Config {
            endpoint,
            port,
            stats: dir.path().join("turns.jsonl"),
            ..Config::from_env()
        };
        let opened = json!({"claude.ai": {"window": "0x1", "token": TOKEN}});
        std::fs::write(config.pages_file(), opened.to_string()).unwrap();
        Self { config, _dir: dir }
    }

    /// Chạy `test` trong lúc engine đang chạy.
    pub async fn with_engine<T>(&self, test: impl Future<Output = T>) -> T {
        let engine = serve(self.config.clone(), std::future::pending());
        tokio::select! {
            ended = engine => panic!("engine tắt sớm: {ended:?}"),
            result = timeout(Duration::from_secs(20), test) => result.unwrap(),
        }
    }

    pub async fn watch(&self) -> StateStream {
        loop {
            match watch(&self.config.endpoint).await {
                Ok(stream) => return stream,
                Err(ClientError::NotRunning(_)) => sleep(Duration::from_millis(20)).await,
                Err(e) => panic!("{e}"),
            }
        }
    }

    pub async fn ask(&self, request: Value) -> Value {
        call(&self.config.endpoint, &request).await.unwrap()
    }

    /// Nối vào như extension rồi gửi các tin này. Đóng kết nối khi giá trị trả về bị bỏ.
    pub async fn extension(&self, messages: &[Value]) -> impl Sized + use<> {
        let mut request = format!("ws://127.0.0.1:{}", self.config.port)
            .into_client_request()
            .unwrap();
        let origin = self.config.origin.parse().unwrap();
        request.headers_mut().insert("origin", origin);
        let (mut socket, _) = connect_async(request).await.unwrap();
        for m in messages {
            socket.send(Message::text(m.to_string())).await.unwrap();
        }
        socket
    }
}

/// Đọc tới khi gặp trạng thái cần tìm; các bản ở giữa có thể có hoặc không.
pub async fn until(stream: &mut StateStream, wanted: impl Fn(&EngineState) -> bool) -> EngineState {
    loop {
        let state = stream.next().await.unwrap().unwrap(); // `None`: engine đã tắt
        if wanted(&state) {
            return state;
        }
    }
}
