//! Gọi lệnh qua đúng đường IPC của Tauri, với cấu hình và quyền thật; chỉ cửa sổ là giả.

#![cfg(not(windows))] // Windows cần manifest mà chương trình thử không có, nên không khởi động được
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "bài thử: hỏng thì panic là đúng"
)]

use serde_json::{Value, json};
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{App, Listener, Manager};
use tokio::sync::watch;
use voice_bridge_engine::client::Client;
use voice_bridge_engine::settings::Settings;
use voice_bridge_engine::state::EngineView;
use voice_bridge_lib::{Preferences, assemble, connect_interface};

const VIEWS: &str = include_str!("../../tests/contract/engine-view.json");

/// Không bài thử nào được đọc hay ghi cài đặt thật.
fn app() -> (App<MockRuntime>, watch::Sender<EngineView>) {
    app_with_settings(&std::env::temp_dir().join("voice-bridge-interface-test/settings.json"))
}

fn app_with_settings(file: &Path) -> (App<MockRuntime>, watch::Sender<EngineView>) {
    let app = assemble(mock_builder())
        .build(tauri::generate_context!())
        .unwrap();
    let (send, views) = watch::channel(EngineView::Starting);
    // Không có engine nào ở đây: lệnh gửi đi phải thành mã lỗi, không treo.
    let nowhere = std::env::temp_dir().join("voice-bridge-interface-test.sock");
    let client = Client::new(nowhere);
    let preferences = Preferences::new(file.into(), Settings::default(), Some("vi-VN".into()));
    let logs = std::env::temp_dir().join("voice-bridge-interface-test/logs");
    connect_interface(app.handle(), views, client, preferences, logs);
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
    for window in ["main", "overlay"] {
        assert_eq!(call(&app, window, "interface_language"), Ok("vi".into()));
    }
}

fn change(app: &App<MockRuntime>, kind: &str, value: Value) -> Result<Value, Value> {
    let change = json!({"change": {"kind": kind, "value": value}});
    call_with(app, "main", "change_preferences", change)
}

#[test]
fn a_change_is_written_shown_and_told_to_every_window() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let (app, _engine) = app_with_settings(&file);
    let (heard, events) = mpsc::channel();
    app.listen_any("interface-language", move |e| {
        heard.send(e.payload().to_owned()).unwrap();
    });
    for (kind, value) in [
        ("language", json!("en")),
        ("talkKey", json!("ctrl + alt+space")),
        ("keepHistory", json!("oneDay")),
        ("overlayPosition", json!("top")),
        ("checkForUpdates", json!(false)),
        ("microphone", Value::Null),
    ] {
        assert_eq!(change(&app, kind, value), Ok(Value::Null), "{kind}");
    }
    let shown = json!({"language": "en", "talkKey": "Ctrl+Alt+Space", "microphone": null, "overlayPosition": "top", "keepHistory": "oneDay", "checkForUpdates": false, "sources": [], "setUp": false, "startAtLogin": false});
    assert_eq!(call(&app, "main", "preferences"), Ok(shown));
    assert_eq!(
        events.recv_timeout(Duration::from_secs(5)).unwrap(),
        "\"en\""
    );
    assert_eq!(call(&app, "overlay", "interface_language"), Ok("en".into()));
    let written: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(written["talkKey"], "Ctrl+Alt+Space");
    assert_eq!(written["keepHistory"], "oneDay");
}

#[test]
fn a_change_that_cannot_be_used_or_saved_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let blocked = dir.path().join("a-file");
    std::fs::write(&blocked, "").unwrap();
    let (app, _engine) = app_with_settings(&blocked.join("settings.json"));
    let before = call(&app, "main", "preferences").unwrap();
    for (kind, value, code) in [
        ("talkKey", json!("a"), "BAD_SHORTCUT"),
        ("talkKey", json!("F9\" }) os.execute("), "BAD_SHORTCUT"),
        ("talkKey", json!("F10"), "SETTINGS_NOT_SAVED"),
        ("sources", json!([]), "BAD_COMMAND"),
        ("setUp", json!([]), "BAD_COMMAND"),
        ("startAtLogin", json!(true), "UNSUPPORTED"), // cửa sổ giả không có phần này
    ] {
        assert_eq!(change(&app, kind, value), Err(json!({"code": code})));
    }
    // Chỉ nhận micro đang cắm. Máy CI có thể còn không xem được danh sách.
    let unknown = change(&app, "microphone", json!("--help")).unwrap_err();
    assert!(
        ["NO_MICROPHONE", "MICROPHONE_FAILED"].contains(&unknown["code"].as_str().unwrap()),
        "{unknown}"
    );
    let hidden = change(&app, "overlayPosition", json!("hidden")).unwrap_err();
    assert!(hidden.to_string().contains("unknown variant"), "{hidden}");
    let odd = change(&app, "keepHistory", json!("forEver")).unwrap_err();
    assert!(odd.to_string().contains("unknown variant"), "{odd}");
    assert_eq!(call(&app, "main", "preferences"), Ok(before));
}

/// Nguồn đi vào dòng lệnh của trình duyệt, nên giao diện chỉ chọn được trong những thứ Rust biết.
#[test]
fn sources_are_chosen_together_with_the_agreement() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let (app, _engine) = app_with_settings(&file);
    let source =
        |site: &str, profile: &str| json!({"site": site, "browser": "chrome", "profile": profile});
    let set_up = || call(&app, "main", "preferences").unwrap()["setUp"].clone();

    let one = json!([source("claude", "Default")]);
    assert_eq!(change(&app, "sources", one.clone()), Ok(Value::Null));
    assert_eq!(set_up(), json!(false), "chọn nguồn chưa phải là đồng ý");
    assert_eq!(change(&app, "setUp", one), Ok(Value::Null));
    assert_eq!(set_up(), json!(true));

    let two = json!([source("grok", "Profile 1"), source("claude", "Default")]);
    assert_eq!(change(&app, "sources", two.clone()), Ok(Value::Null));
    let shown = call(&app, "main", "preferences").unwrap();
    assert_eq!((&shown["sources"], &shown["setUp"]), (&two, &json!(true)));

    let twice = json!([source("claude", "Default"), source("claude", "Profile 1")]);
    let refused = change(&app, "sources", twice);
    assert_eq!(refused, Err(json!({"code": "BAD_COMMAND"})));
    let odd = change(&app, "sources", json!([source("evil.com", "Default")])).unwrap_err();
    assert!(odd.to_string().contains("evil.com"), "{odd}");
    assert_eq!(call(&app, "main", "preferences").unwrap()["sources"], two);
}

#[test]
fn only_the_main_window_can_look_for_browsers_and_microphones_and_show_a_page() {
    let (app, _engine) = app();
    let found = call(&app, "main", "browser_choices").unwrap();
    for browser in found.as_array().unwrap() {
        let keys: Vec<&String> = browser.as_object().unwrap().keys().collect();
        assert_eq!(keys, ["id", "profiles"], "không lộ đường dẫn trên máy");
    }
    match call(&app, "main", "microphones") {
        Ok(found) => {
            for microphone in found.as_array().unwrap() {
                assert!(microphone["id"].is_string() && microphone["name"].is_string());
            }
        }
        // Máy CI không có phần âm thanh nào.
        Err(e) => assert_eq!(e, json!({"code": "MICROPHONE_FAILED"})),
    }
    for command in ["show_source", "unblock_microphone"] {
        let sent = call_with(&app, "main", command, json!({"host": "claude.ai"}));
        assert_eq!(
            sent,
            Err(json!({"code": "ENGINE_NOT_RUNNING"})),
            "{command}"
        );
    }
    // Không đọc ảnh thật của máy chạy bài thử. Đường dẫn không lấy từ dữ liệu gửi lên.
    for profile in ["no such profile", "../../etc/passwd", "/etc/passwd"] {
        let args = json!({"browser": "chrome", "profile": profile});
        let sent = call_with(&app, "main", "profile_picture", args);
        assert_eq!(sent, Ok(json!([])), "{profile}");
    }
    let odd = json!({"browser": "netscape", "profile": "Default"});
    call_with(&app, "main", "profile_picture", odd).unwrap_err();
    for (command, args) in [
        ("browser_choices", json!({})),
        (
            "profile_picture",
            json!({"browser": "chrome", "profile": "Default"}),
        ),
        ("show_source", json!({"host": "claude.ai"})),
        ("unblock_microphone", json!({"host": "claude.ai"})),
        ("microphones", json!({})),
    ] {
        let e = call_with(&app, "overlay", command, args).unwrap_err();
        assert!(e.to_string().contains("not allowed"), "{e}");
    }
}

/// Địa chỉ nằm ở Rust: giao diện bị chiếm cũng không mở được trang nào khác.
#[test]
fn only_known_pages_can_be_opened_and_only_from_the_main_window() {
    let (app, _engine) = app();
    let open = |window: &str, page: &str| {
        let e = call_with(&app, window, "open_page", json!({ "page": page })).unwrap_err();
        e.to_string()
    };
    let refused = open("main", "https://evil.com");
    assert!(refused.contains("unknown variant"), "{refused}");
    for command in ["new_version", "problem_report"] {
        call(&app, "main", command).unwrap();
        let e = call(&app, "overlay", command).unwrap_err();
        assert!(e.to_string().contains("not allowed"), "{e}");
    }
    let refused = open("overlay", "newVersion");
    assert!(refused.contains("not allowed"), "{refused}");
}

#[test]
fn the_overlay_cannot_read_or_change_the_settings_or_quit() {
    let (app, _engine) = app();
    for command in ["preferences", "change_preferences", "quit"] {
        let e = call(&app, "overlay", command).unwrap_err();
        assert!(e.to_string().contains("not allowed"), "{e}");
    }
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
