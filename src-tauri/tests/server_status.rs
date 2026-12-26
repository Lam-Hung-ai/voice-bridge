//! Gọi lệnh qua đúng đường IPC của Tauri, với cấu hình và quyền thật, chỉ thay cửa sổ và server bằng bản giả.

#![cfg(unix)] // server giả nghe trên Unix socket
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "bài thử: hỏng thì panic là đúng"
)]

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::thread;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tempfile::TempDir;
use voice_bridge_lib::{assemble, server::ServerSocket};

const FROM_DAEMON: &str = include_str!("../../tests/contract/daemon-status.json");
const TO_UI: &str = include_str!("../../tests/contract/server-status.json");

/// Server giả: kiểm tra câu hỏi rồi trả `reply`; `None` là im lặng.
fn fake_server(dir: &TempDir, reply: Option<String>) {
    let listener = UnixListener::bind(dir.path().join("s")).unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&line).unwrap(),
            json!({"op": "status"})
        );
        match reply {
            Some(r) => stream.write_all(format!("{r}\n").as_bytes()).unwrap(),
            None => drop(reader.read_line(&mut line)), // giữ kết nối tới khi bên kia bỏ
        }
    });
}

fn ask(socket: &Path, window: &str) -> Result<Value, Value> {
    let app = assemble(mock_builder(), ServerSocket::new(socket.to_owned()))
        .build(tauri::generate_context!())
        .unwrap();
    let webview = tauri::WebviewWindowBuilder::new(&app, window, Default::default())
        .build()
        .unwrap();
    let request = InvokeRequest {
        cmd: "server_status".into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: "tauri://localhost".parse().unwrap(),
        body: InvokeBody::default(),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    get_ipc_response(&webview, request).map(|b| b.deserialize().unwrap())
}

fn one_line(json: &str) -> String {
    serde_json::from_str::<Value>(json).unwrap().to_string()
}

fn error_code(result: Result<Value, Value>) -> String {
    let e = result.unwrap_err();
    e["code"].as_str().unwrap_or_else(|| panic!("{e}")).into()
}

#[test]
fn daemon_reply_becomes_the_agreed_ui_contract() {
    let dir = TempDir::new().unwrap();
    fake_server(&dir, Some(one_line(FROM_DAEMON)));
    let expected: Value = serde_json::from_str(TO_UI).unwrap();
    assert_eq!(ask(&dir.path().join("s"), "main"), Ok(expected));
}

#[test]
fn missing_server_is_reported() {
    let dir = TempDir::new().unwrap();
    assert_eq!(
        error_code(ask(&dir.path().join("s"), "main")),
        "SERVER_NOT_RUNNING"
    );
}

#[test]
fn silent_server_times_out() {
    let dir = TempDir::new().unwrap();
    fake_server(&dir, None);
    assert_eq!(
        error_code(ask(&dir.path().join("s"), "main")),
        "SERVER_TIMEOUT"
    );
}

#[test]
fn unexpected_replies_are_rejected_without_leaking_them() {
    for reply in [
        "",
        "not json",
        r#"{"type":"error","error":"secret"}"#,
        r#"{"tien_ich":1}"#,
    ] {
        let dir = TempDir::new().unwrap();
        fake_server(&dir, Some(reply.into()));
        let e = ask(&dir.path().join("s"), "main").unwrap_err();
        assert_eq!(e["code"], "BAD_REPLY", "{reply}");
        assert!(!e.to_string().contains("secret"));
    }
}

#[test]
fn window_without_the_permission_is_refused() {
    let dir = TempDir::new().unwrap();
    fake_server(&dir, Some(one_line(FROM_DAEMON)));
    let e = ask(&dir.path().join("s"), "other").unwrap_err();
    assert!(e.to_string().contains("not allowed"), "{e}");
}
