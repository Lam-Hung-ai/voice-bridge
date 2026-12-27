//! Engine thật với extension giả: giao diện thấy đúng trạng thái, và bên nhận hỏng không ảnh hưởng ai.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "bài thử: hỏng thì panic là đúng"
)]

use futures_util::SinkExt;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::task::LocalSet;
use tokio::time::{sleep, timeout};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use voice_bridge_engine::client::{ClientError, StateStream, call, watch};
use voice_bridge_engine::config::Config;
use voice_bridge_engine::serve;
use voice_bridge_engine::state::{EngineState, ExtensionStatus, Outcome, Source, SourceStatus};

struct Bench {
    config: Config,
    _dir: tempfile::TempDir,
}

impl Bench {
    async fn new() -> Self {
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
        Self { config, _dir: dir }
    }

    /// Chạy `test` trong lúc engine đang chạy.
    async fn with_engine<T>(&self, test: impl Future<Output = T>) -> T {
        let engine = serve(self.config.clone(), std::future::pending());
        tokio::select! {
            ended = engine => panic!("engine tắt sớm: {ended:?}"),
            result = timeout(Duration::from_secs(20), test) => result.unwrap(),
        }
    }

    async fn watch(&self) -> StateStream {
        loop {
            match watch(&self.config.endpoint).await {
                Ok(stream) => return stream,
                Err(ClientError::NotRunning(_)) => sleep(Duration::from_millis(20)).await,
                Err(e) => panic!("{e}"),
            }
        }
    }

    async fn ask(&self, request: Value) -> Value {
        call(&self.config.endpoint, &request).await.unwrap()
    }

    /// Nối vào như extension rồi gửi các tin này. Đóng kết nối khi giá trị trả về bị bỏ.
    async fn extension(&self, messages: &[Value]) -> impl Sized + use<> {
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
async fn until(stream: &mut StateStream, wanted: impl Fn(&EngineState) -> bool) -> EngineState {
    loop {
        let state = stream.next().await.unwrap().unwrap(); // `None`: engine đã tắt
        if wanted(&state) {
            return state;
        }
    }
}

fn tabs(protocol: u64, consent: bool) -> Value {
    json!({"type": "tabs", "hosts": ["claude.ai"], "version": "1", "protocol": protocol, "consent": consent})
}

#[tokio::test]
async fn the_interface_sees_the_extension_and_its_pages_come_and_go() {
    let bench = Bench::new().await;
    let test = async {
        let mut states = bench.watch().await;
        let first = states.next().await.unwrap().unwrap();
        assert_eq!(first, EngineState::default(), "có ngay trạng thái đầu");

        let ready = json!({"type": "info", "host": "claude.ai", "ready": true, "start": "Dictate"});
        let extension = bench.extension(&[tabs(1, true), ready]).await;
        let ready = |s: &EngineState| {
            s.sources
                == [Source {
                    host: "claude.ai".into(),
                    status: SourceStatus::Ready,
                }]
        };
        let state = until(&mut states, ready).await;
        assert_eq!(state.extension, ExtensionStatus::Connected);

        drop(extension);
        let gone = until(&mut states, |s| s.sources.is_empty()).await;
        assert_eq!(gone.extension, ExtensionStatus::Disconnected);
    };
    LocalSet::new().run_until(bench.with_engine(test)).await;
}

#[tokio::test]
async fn why_the_extension_cannot_be_used_is_told_apart() {
    for (message, expected, code) in [
        (
            tabs(0, true),
            ExtensionStatus::Outdated,
            "EXTENSION_OUTDATED",
        ),
        (tabs(2, true), ExtensionStatus::AppOutdated, "APP_OUTDATED"),
        (
            tabs(1, false),
            ExtensionStatus::NeedsConsent,
            "CONSENT_NEEDED",
        ),
    ] {
        let bench = Bench::new().await;
        let test = async {
            let mut states = bench.watch().await;
            let _extension = bench.extension(&[message]).await;
            until(&mut states, |s| s.extension == expected).await;
            let refused = bench.ask(json!({"op": "start"})).await;
            assert_eq!(refused["code"], code, "{refused}");
        };
        LocalSet::new().run_until(bench.with_engine(test)).await;
    }
}

/// Lượt hỏng vẫn phải tới giao diện, bằng mã, không kèm chi tiết.
#[tokio::test]
async fn a_failed_turn_is_reported_with_a_code() {
    let bench = Bench::new().await;
    let test = async {
        let mut states = bench.watch().await;
        let _extension = bench.extension(&[tabs(1, true)]).await;
        until(&mut states, |s| !s.sources.is_empty()).await;
        let missing = json!({"op": "file", "file": "không-có.wav", "site": "claude"});
        let reply = bench.ask(missing).await;
        assert_eq!(reply["code"], "FILE_UNREADABLE", "{reply}");
        let state = until(&mut states, |s| s.last_turn.is_some()).await;
        let expected = Outcome::Failed {
            code: "FILE_UNREADABLE".into(),
        };
        assert_eq!(state.last_turn.unwrap().outcome, expected);
        assert_eq!(state.recording, None);
    };
    LocalSet::new().run_until(bench.with_engine(test)).await;
}

#[tokio::test]
async fn a_watcher_that_never_reads_or_leaves_does_not_block_others() {
    let bench = Bench::new().await;
    let test = async {
        let _never_reads = bench.watch().await;
        drop(bench.watch().await);
        let mut states = bench.watch().await;
        for _ in 0..200 {
            let extension = bench.extension(&[tabs(1, true)]).await;
            drop(extension);
        }
        let _extension = bench.extension(&[tabs(1, true)]).await;
        until(&mut states, |s| !s.sources.is_empty()).await;
        assert_eq!(bench.ask(json!({"op": "status"})).await["type"], "status");
    };
    LocalSet::new().run_until(bench.with_engine(test)).await;
}
