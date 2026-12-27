//! Engine thật với extension giả: giao diện thấy đúng trạng thái, và bên nhận hỏng không ảnh hưởng ai.

use crate::bench::{Bench, TOKEN, until};
use serde_json::{Value, json};
use tokio::task::LocalSet;
use voice_bridge_engine::state::{EngineState, ExtensionStatus, Outcome, Source, SourceStatus};

fn tabs(protocol: u64, consent: bool) -> Value {
    json!({"type": "tabs", "tabs": [{"host": "claude.ai", "token": TOKEN}], "version": "1", "protocol": protocol, "consent": consent})
}

#[tokio::test]
async fn the_interface_sees_the_extension_and_its_pages_come_and_go() {
    let bench = Bench::new().await;
    let test = async {
        let mut states = bench.watch().await;
        let first = states.next().await.unwrap().unwrap();
        assert_eq!(first, EngineState::default(), "có ngay trạng thái đầu");

        let ready = json!({"type": "info", "host": "claude.ai", "tab": TOKEN, "ready": true, "start": "Dictate"});
        let extension = bench.extension(&[tabs(2, true), ready]).await;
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
        (tabs(3, true), ExtensionStatus::AppOutdated, "APP_OUTDATED"),
        (
            tabs(2, false),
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
        let _extension = bench.extension(&[tabs(2, true)]).await;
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
            let extension = bench.extension(&[tabs(2, true)]).await;
            drop(extension);
        }
        let _extension = bench.extension(&[tabs(2, true)]).await;
        until(&mut states, |s| !s.sources.is_empty()).await;
        assert_eq!(bench.ask(json!({"op": "status"})).await["type"], "status");
    };
    LocalSet::new().run_until(bench.with_engine(test)).await;
}
