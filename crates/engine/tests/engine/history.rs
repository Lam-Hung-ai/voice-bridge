//! Lịch sử đi trọn đường: từ tin của extension, qua đĩa, tới bên đọc.

use crate::bench::{Bench, TOKEN, until};
use serde_json::json;
use tokio::task::LocalSet;
use voice_bridge_engine::client::Client;
use voice_bridge_engine::history::EntryContent;
use voice_bridge_engine::settings::KeepHistory;

/// Người dùng dán cả một tài liệu vào ô chat. Một dòng như vậy không được làm hỏng cả danh sách.
#[tokio::test]
async fn a_draft_as_long_as_a_document_can_still_be_read_back() {
    let mut bench = Bench::new().await;
    bench.config.keep_history = Some(KeepHistory::FourteenDays);
    let document = "\"Chương một\"\n\tđoạn văn có dấu nháy và xuống dòng\n".repeat(60_000);
    assert!(document.len() > 3 << 20);
    let test = async {
        let mut states = bench.watch().await;
        let draft =
            |text: &str| json!({"type": "draft", "host": "claude.ai", "tab": TOKEN, "text": text});
        let tabs = json!({"type": "tabs", "tabs": [{"host": "claude.ai", "token": TOKEN}], "version": "1", "protocol": 3});
        let _extension = bench
            .extension(&[tabs, draft("ngắn"), draft(&document)])
            .await;
        let both = |s: &voice_bridge_engine::state::EngineState| {
            s.history.as_ref().is_some_and(|h| h.revision == 2)
        };
        until(&mut states, both).await;

        let client = Client::new(bench.config.endpoint.clone());
        let first = client.history(None).await.unwrap();
        assert_eq!(first.entries.len(), 1);
        assert_eq!(first.entries[0].text(), Some(document.as_str()));
        assert!(first.more);
        let second = client.history(Some(first.entries[0].id)).await.unwrap();
        let short = EntryContent::Draft {
            text: "ngắn".into(),
            host: "claude.ai".into(),
        };
        assert_eq!(second.entries[0].content, short);
        assert!(!second.more);
    };
    LocalSet::new().run_until(bench.with_engine(test)).await;
}
