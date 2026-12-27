//! Gọi lệnh qua đúng đường IPC của Tauri, với cấu hình và quyền thật; chỉ cửa sổ là giả.

#![cfg(not(windows))] // Windows cần manifest mà chương trình thử không có, nên không khởi động được
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "bài thử: hỏng thì panic là đúng"
)]

use serde_json::{Value, json};
use std::sync::mpsc;
use std::time::Duration;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{App, Listener, Manager};
use tokio::sync::watch;
use voice_bridge_engine::client::Client;
use voice_bridge_engine::settings::InterfaceLanguage;
use voice_bridge_engine::state::EngineView;
use voice_bridge_lib::{assemble, connect_interface};

const VIEWS: &str = include_str!("../../tests/contract/engine-view.json");

fn app() -> (App<MockRuntime>, watch::Sender<EngineView>) {
    let app = assemble(mock_builder())
        .build(tauri::generate_context!())
        .unwrap();
    let (send, views) = watch::channel(EngineView::Starting);
    // Không có engine nào ở đây: lệnh gửi đi phải thành mã lỗi, không treo.
    let nowhere = std::env::temp_dir().join("voice-bridge-interface-test.sock");
    let client = Client::new(nowhere);
    connect_interface(app.handle(), views, client, InterfaceLanguage::Vi);
    (app, send)
}

fn call(app: &App<MockRuntime>, window: &str, command: &str) -> Result<Value, Value> {
    call_with(app, window, command, json!({}))
}

fn call_with(
    app: &App<MockRuntime>,
    window: &str,
    command: &str,
    args: Value,
) -> Result<Value, Value> {
    let webview = app.get_webview_window(window).unwrap_or_else(|| {
        let new = tauri::WebviewWindowBuilder::new(app, window, Default::default());
        new.build().unwrap()
    });
    let request = InvokeRequest {
        cmd: command.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: "tauri://localhost".parse().unwrap(),
        body: InvokeBody::Json(args),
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
fn the_buttons_reach_the_engine_and_only_know_error_codes() {
    let (app, _engine) = app();
    let press = |action: &str| call_with(&app, "overlay", "talk", json!({"action": action}));
    assert_eq!(press("cancel"), Err(json!({"code": "ENGINE_NOT_RUNNING"})));
    let refused = press("press").unwrap_err();
    assert!(refused.to_string().contains("unknown variant"), "{refused}");
}

/// Cửa sổ chính chỉ được xem, không điều khiển được micro.
#[test]
fn only_the_overlay_can_control_a_turn() {
    let (app, _engine) = app();
    let e = call_with(&app, "main", "talk", json!({"action": "finish"})).unwrap_err();
    assert!(e.to_string().contains("not allowed"), "{e}");
}

/// Khung nổi luôn nằm trên mọi cửa sổ, nên không được cầm nội dung đã nói.
#[test]
fn only_the_main_window_can_read_the_history() {
    let (app, _engine) = app();
    for (command, args) in [
        ("history_page", json!({})),
        ("history_page", json!({"before": 7})),
        ("retry_entry", json!({"entry": 7})),
    ] {
        let no_engine = Err(json!({"code": "ENGINE_NOT_RUNNING"}));
        assert_eq!(call_with(&app, "main", command, args.clone()), no_engine);
        let e = call_with(&app, "overlay", command, args).unwrap_err();
        assert!(e.to_string().contains("not allowed"), "{e}");
    }
    let odd = call_with(&app, "main", "retry_entry", json!({"entry": -1})).unwrap_err();
    assert!(odd.to_string().contains("invalid"), "{odd}");
}

#[test]
fn a_window_without_the_permission_is_refused() {
    let (app, _engine) = app();
    let e = call(&app, "other", "engine_view").unwrap_err();
    assert!(e.to_string().contains("not allowed"), "{e}");
}
