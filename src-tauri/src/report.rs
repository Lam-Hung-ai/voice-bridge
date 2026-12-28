//! Báo cáo để người dùng đính kèm khi báo lỗi. Ứng dụng không tự gửi đi đâu: họ đọc hết, rồi tự dán vào trang GitHub của dự án, nơi ai
//! cũng xem được. Vì vậy ở đây không có nội dung nói, và mọi thứ chỉ ra người dùng là ai đều bị che.

use crate::Preferences;
use crate::commands::CommandError;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use tauri::State;
use tokio::sync::watch;
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_engine::settings::Settings;
use voice_bridge_engine::state::{EngineView, KeyStatus};

/// Phần cuối nhật ký là phần có lỗi. Dài hơn thì không ai đọc hết trước khi gửi.
const LOG_LINES: usize = 150;

pub struct LogFolder(pub PathBuf);

#[tauri::command]
pub async fn problem_report(
    views: State<'_, watch::Receiver<EngineView>>,
    preferences: State<'_, Preferences>,
    logs: State<'_, LogFolder>,
) -> Result<String, CommandError> {
    let view = views.borrow().clone();
    let settings = preferences.current().await;
    let logs = logs.0.clone();
    let written = tauri::async_runtime::spawn_blocking(move || {
        let log = last_log_lines(&logs);
        let secrets = Secrets::of_this_machine(&settings);
        secrets.hide(&write(view, &settings, &system(), &log))
    });
    written.await.map_err(|e| {
        log::error!("việc soạn báo cáo bị ngắt: {e}");
        ErrorCode::Internal.into()
    })
}

fn write(mut view: EngineView, settings: &Settings, system: &str, log: &str) -> String {
    // Lệnh gán phím là do người dùng tự viết, có thể có đường dẫn hay tên riêng.
    if let EngineView::Running { state } = &mut view
        && let Some(key) = &mut state.talk_key
        && let KeyStatus::Taken { by } = &mut key.status
    {
        "…".clone_into(by);
    }
    let state = serde_json::to_string_pretty(&view).unwrap_or_else(|e| e.to_string());
    let mut out = String::new();
    // Ghi vào String thì không hỏng được.
    let _ = writeln!(
        out,
        "Voice bridge {}\n{system}\n",
        env!("CARGO_PKG_VERSION")
    );
    let _ = writeln!(
        out,
        "language {:?}, key {}, microphone {}, overlay {:?}, history {:?}",
        settings.language,
        settings.talk_key,
        settings.microphone.as_ref().map_or("default", |_| "chosen"),
        settings.overlay_position,
        settings.keep_history,
    );
    for source in settings.sources.iter().flatten() {
        let _ = writeln!(out, "{} in {:?}", source.site.host(), source.browser);
    }
    let _ = write!(out, "\n{state}\n\n{log}");
    out
}

fn system() -> String {
    let name = std::fs::read_to_string("/etc/os-release").ok();
    let name = name.as_deref().and_then(|file| {
        let line = file.lines().find_map(|l| l.strip_prefix("PRETTY_NAME="))?;
        Some(line.trim_matches('"'))
    });
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    format!("{} {arch} {desktop}", name.unwrap_or(os))
}

/// Tệp đang ghi có thể vừa được thay, nên lấy tệp mới sửa nhất.
fn last_log_lines(dir: &Path) -> String {
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let newest = files
        .filter(|file| file.path().extension().is_some_and(|e| e == "log"))
        .max_by_key(|file| file.metadata().and_then(|m| m.modified()).ok());
    // Nhật ký tối đa 1 MB mỗi tệp. Không đọc được thì báo cáo vẫn dùng được, chỉ thiếu phần này.
    let all = newest.and_then(|file| std::fs::read(file.path()).ok());
    let all = String::from_utf8_lossy(&all.unwrap_or_default()).into_owned();
    let lines: Vec<&str> = all.lines().collect();
    lines[lines.len().saturating_sub(LOG_LINES)..].join("\n")
}

/// Những chữ chỉ ra người dùng là ai, và chữ thay vào.
struct Secrets(Vec<(String, &'static str)>);

impl Secrets {
    fn of_this_machine(settings: &Settings) -> Self {
        let read = |name: &str| std::env::var(name).unwrap_or_default();
        let mut found = vec![
            (read("HOME"), "~"),
            (read("USERPROFILE"), "~"),
            (read("USER"), "<user>"),
            (read("USERNAME"), "<user>"),
        ];
        // Tai nghe hay mang tên chủ: "AirPods của Hùng".
        if let Some(microphone) = &settings.microphone {
            found.push((microphone.name.clone(), "<microphone>"));
            found.push((microphone.id.clone(), "<microphone>"));
        }
        let profiles = settings.sources.iter().flatten().map(|s| &s.profile);
        for profile in profiles.filter(|name| *name != "Default") {
            found.push((profile.clone(), "<profile>"));
        }
        Self::new(found)
    }

    fn new(mut found: Vec<(String, &'static str)>) -> Self {
        // Chữ quá ngắn thì trúng nhầm khắp nơi. Chữ dài thay trước: đường dẫn nhà có chứa tên người dùng.
        found.retain(|(text, _)| text.chars().count() >= 3);
        found.sort_by_key(|(text, _)| std::cmp::Reverse(text.len()));
        Self(found)
    }

    fn hide(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for (secret, shown) in &self.0 {
            text = text.replace(secret, shown);
        }
        without_emails(&text)
    }
}

fn without_emails(text: &str) -> String {
    let name = |c: char| c.is_alphanumeric() || "._%+-".contains(c);
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('@') {
        let (before, after) = (&rest[..at], &rest[at + 1..]);
        let kept = before.trim_end_matches(name);
        let host = after.len() - after.trim_start_matches(name).len();
        if kept.len() < before.len() && after[..host].contains('.') {
            out.push_str(kept);
            out.push_str("<email>");
            rest = &after[host..];
        } else {
            out.push_str(&rest[..=at]);
            rest = after;
        }
    }
    out + rest
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "bài thử: hỏng thì panic là đúng")]
mod tests {
    use super::*;
    use serde_json::json;

    fn settings() -> Settings {
        serde_json::from_value(json!({
            "microphone": {"id": "bluez_input.AA_BB", "name": "Tai nghe của Hùng"},
            "sources": [{"site": "claude", "browser": "chrome", "profile": "Profile Work"}],
        }))
        .unwrap()
    }

    fn secrets(settings: &Settings) -> Secrets {
        let mut all = Secrets::of_this_machine(settings).0;
        all.push(("/home/hungnguyen".into(), "~"));
        all.push(("hungnguyen".into(), "<user>"));
        Secrets::new(all)
    }

    #[test]
    fn nothing_in_the_report_says_who_the_user_is() {
        let view = serde_json::from_value(json!({"kind": "running", "state": {
            "extension": "connected",
            "sources": [{"host": "claude.ai", "status": "ready"}],
            "recording": null, "processing": null, "lastTurn": null, "history": null,
            "talkKey": {"shortcut": "F9", "status": {"kind": "taken", "by": "exec, /home/hungnguyen/ghi-am.sh"}},
            "overlay": {"kind": "hidden"},
        }}))
        .unwrap();
        let log = "[WARN] không mở được /home/hungnguyen/.config/x\n\
                   [INFO] hungnguyen: Tai nghe của Hùng, bluez_input.AA_BB, Profile Work\n\
                   [WARN] trang của hung.nguyen+chat@example.com.vn, và (a@b.co)";
        let settings = settings();
        let report = secrets(&settings).hide(&write(view, &settings, "Omarchy x86_64", log));

        for private in [
            "ungnguyen",
            "Hùng",
            "AA_BB",
            "Work",
            "example",
            "a@b",
            "ghi-am",
        ] {
            assert!(!report.contains(private), "còn {private}:\n{report}");
        }
        for useful in [
            env!("CARGO_PKG_VERSION"),
            "Omarchy x86_64",
            "claude.ai in Chrome",
            "\"status\": \"ready\"",
            "không mở được ~/.config/x",
            "<user>: <microphone>, <microphone>, <profile>",
            "trang của <email>, và (<email>)",
        ] {
            assert!(report.contains(useful), "thiếu {useful}:\n{report}");
        }
    }

    #[test]
    fn what_only_looks_like_an_email_stays() {
        for text in [
            "",
            "@",
            "a@b",
            "@media (x)",
            "gói @types/node 1.2",
            "xong @ 5.2",
        ] {
            assert_eq!(without_emails(text), text);
        }
    }

    #[test]
    fn only_the_end_of_the_newest_log_is_taken() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(last_log_lines(&dir.path().join("none")), "");
        std::fs::write(dir.path().join("old.log"), "cũ").unwrap();
        std::fs::write(dir.path().join("other.txt"), "không phải nhật ký").unwrap();
        let old = std::fs::File::options()
            .write(true)
            .open(dir.path().join("old.log"));
        old.unwrap().set_modified(std::time::UNIX_EPOCH).unwrap();
        let lines: Vec<String> = (0..500).map(|n| format!("dòng {n}")).collect();
        std::fs::write(dir.path().join("voice-bridge.log"), lines.join("\n")).unwrap();
        let taken = last_log_lines(dir.path());
        assert_eq!(taken.lines().count(), LOG_LINES);
        assert!(taken.starts_with("dòng 350\n") && taken.ends_with("dòng 499"));
    }
}
