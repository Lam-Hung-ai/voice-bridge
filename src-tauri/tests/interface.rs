//! Gọi lệnh qua đúng đường IPC của Tauri, với cấu hình và quyền thật; chỉ cửa sổ là giả.

#![cfg(not(windows))] // Windows cần manifest mà chương trình thử không có, nên không khởi động được
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "bài thử: hỏng thì panic là đúng"
)]

use serde_json::Value;
use std::sync::mpsc;
use std::time::Duration;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{App, Listener};
use tokio::sync::watch;
use voice_bridge_engine::settings::InterfaceLanguage;
use voice_bridge_engine::state::EngineView;
use voice_bridge_lib::{assemble, connect_interface};

const VIEWS: &str = include_str!("../../tests/contract/engine-view.json");

fn app() -> (App<MockRuntime>, watch::Sender<EngineView>) {
    let app = assemble(mock_builder())
        .build(tauri::generate_context!())
        .unwrap();
    let (send, views) = watch::channel(EngineView::Starting);
    connect_interface(app.handle(), views, InterfaceLanguage::Vi);
    (app, send)
}

fn call(app: &App<MockRuntime>, window: &str, command: &str) -> Result<Value, Value> {
    let webview = tauri::WebviewWindowBuilder::new(app, window, Default::default())
        .build()
        .unwrap();
    let request = InvokeRequest {
        cmd: command.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: "tauri://localhost".parse().unwrap(),
        body: InvokeBody::default(),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    get_ipc_response(&webview, request).map(|b| b.deserialize().unwrap())
}

#[test]
fn every_change_reaches_the_interface_and_can_be_asked_for() {
    let (app, engine) = app();
    let (heard, events) = mpsc::channel();
    app.listen_any("engine-view", move |e| {
        heard.send(e.payload().to_owned()).unwrap();
    });
    let views: Vec<Value> = serde_json::from_str(VIEWS).unwrap();
    for (n, view) in views.iter().enumerate() {
        engine.send_replace(serde_json::from_value(view.clone()).unwrap());
        let event = events.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&event).unwrap(), *view);
        if n + 1 == views.len() {
            assert_eq!(call(&app, "main", "engine_view").as_ref(), Ok(view));
        }
    }
}

#[test]
fn the_interface_is_told_which_language_to_use() {
    let (app, _engine) = app();
    assert_eq!(call(&app, "main", "interface_language"), Ok("vi".into()));
}

#[test]
fn a_window_without_the_permission_is_refused() {
    let (app, _engine) = app();
    let e = call(&app, "other", "engine_view").unwrap_err();
    assert!(e.to_string().contains("not allowed"), "{e}");
}
