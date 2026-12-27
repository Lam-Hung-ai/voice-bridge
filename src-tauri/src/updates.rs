//! Mỗi ngày hỏi GitHub một lần xem có bản mới không. Không gửi gì về người dùng hay máy của họ, và không tự tải gì về. Mất mạng thì im
//! lặng, lần sau hỏi lại.

use crate::Preferences;
use semver::Version;
use serde::Deserialize;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};
use tokio::sync::Notify;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use voice_bridge_engine::config;

/// Sự kiện gửi cho cửa sổ chính; dữ liệu giống lệnh `new_version`.
const CHANGED: &str = "new-version";
const LATEST: &str = "https://api.github.com/repos/Lam-Hung-ai/voice-bridge/releases/latest";
const EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// Máy ngủ thì đồng hồ đếm lùi đứng lại, nên mỗi tiếng xem giờ thật một lần.
const LOOK: Duration = Duration::from_secs(60 * 60);
/// Câu trả lời của GitHub chừng vài chục KB.
const LONGEST_ANSWER: u64 = 1024 * 1024;

/// Bản mới hơn bản đang chạy, nếu đã thấy.
#[derive(Default)]
pub struct NewVersion {
    found: Mutex<Option<String>>,
    look: Notify,
}

impl NewVersion {
    fn get(&self) -> Option<String> {
        self.found
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// `true` nếu khác lần trước.
    fn set(&self, new: Option<&String>) -> bool {
        let mut found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        let changed = found.as_ref() != new;
        *found = new.cloned();
        changed
    }
}

#[tauri::command]
pub fn new_version(found: State<'_, NewVersion>) -> Option<String> {
    found.get()
}

/// Người dùng vừa đổi cài đặt: tắt thì thôi báo ngay, bật thì hỏi ngay nếu đã tới hạn.
pub fn look_now<R: Runtime>(app: &AppHandle<R>) {
    app.state::<NewVersion>().look.notify_one();
}

pub fn follow(app: &AppHandle) {
    let from = std::env::var("VOICE_BRIDGE_UPDATES").unwrap_or_else(|_| LATEST.into());
    if from.is_empty() || cfg!(debug_assertions) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            let settings = app.state::<Preferences>().current().await;
            // Chưa qua màn hình đầu thì chưa gọi ra ngoài.
            let new = if settings.check_for_updates && settings.is_set_up() {
                let from = from.clone();
                let looked = tauri::async_runtime::spawn_blocking(move || {
                    look(&config::newest_version_file(), &from)
                });
                looked.await.unwrap_or_else(|e| {
                    log::error!("việc hỏi bản mới bị ngắt: {e}");
                    None
                })
            } else {
                None
            };
            let state = app.state::<NewVersion>();
            if state.set(new.as_ref())
                && let Err(e) = app.emit_to("main", CHANGED, &new)
            {
                log::warn!("không báo được bản mới tới giao diện: {e}");
            }
            tokio::select! {
                () = tokio::time::sleep(LOOK) => {}
                () = state.look.notified() => {}
            }
        }
    });
}

/// Hỏi nếu đã tới hạn. Trả về bản mới hơn bản đang chạy.
fn look(file: &Path, from: &str) -> Option<String> {
    if is_due(file) {
        match ask(from) {
            Ok(tag) => {
                if let Err(e) = std::fs::write(file, tag) {
                    log::warn!("không nhớ được là đã hỏi bản mới: {e}");
                }
            }
            Err(e) => log::info!("chưa hỏi được có bản mới không: {e}"),
        }
    }
    newer_than(
        env!("CARGO_PKG_VERSION"),
        &std::fs::read_to_string(file).ok()?,
    )
}

fn is_due(file: &Path) -> bool {
    let asked = file.metadata().and_then(|file| file.modified());
    // Không có tệp là chưa hỏi lần nào. Giờ ở tương lai là đồng hồ vừa bị chỉnh lùi: hỏi lại, để khỏi phải đợi tới lúc đó.
    asked.map_or(true, |at| at.elapsed().map_or(true, |age| age >= EVERY))
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// Tên bản mới nhất. Rỗng: GitHub có trả lời, nhưng chưa có bản nào hoặc nó đang từ chối; hôm nay thôi hỏi.
fn ask(from: &str) -> Result<String, ureq::Error> {
    let system_tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(!cfg!(test))
        .timeout_global(Some(Duration::from_secs(20)))
        .http_status_as_error(false)
        .tls_config(system_tls)
        .user_agent("voice-bridge") // GitHub đòi phải có; không kèm phiên bản hay hệ điều hành
        .build()
        .into();
    let mut answer = agent.get(from).call()?;
    let body = answer.body_mut().with_config();
    let body = body.limit(LONGEST_ANSWER).read_to_string()?;
    Ok(serde_json::from_str(&body).map_or_else(|_| String::new(), |r: Release| r.tag_name))
}

/// Chỉ nhận đúng dạng phiên bản, nên giao diện không bao giờ hiện chữ lạ từ ngoài vào. Bản thử nghiệm thì không báo.
fn newer_than(current: &str, tag: &str) -> Option<String> {
    let tag = tag.trim();
    let latest = Version::parse(tag.strip_prefix('v').unwrap_or(tag)).ok()?;
    let current = Version::parse(current).ok()?;
    (latest > current && latest.pre.is_empty()).then(|| latest.to_string())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "bài thử: hỏng thì panic là đúng")]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::SystemTime;

    /// GitHub giả: trả lời đúng một lần, rồi đưa lại nguyên văn câu hỏi.
    fn github(status: &str, body: &str) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/latest", listener.local_addr().unwrap());
        let answer = format!(
            "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        let served = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut asked = Vec::new();
            let mut byte = [0];
            while !asked.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).unwrap();
                asked.push(byte[0]);
            }
            stream.write_all(answer.as_bytes()).unwrap();
            String::from_utf8(asked).unwrap()
        });
        (address, served)
    }

    #[test]
    fn a_new_version_is_found_once_a_day_without_saying_who_asks() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("newest-version");
        let (address, served) = github("200 OK", r#"{"tag_name":"v999.0.0","name":"x"}"#);
        assert_eq!(look(&file, &address).as_deref(), Some("999.0.0"));

        let asked = served.join().unwrap().to_lowercase();
        let mut headers: Vec<&str> = asked.lines().skip(1).filter(|l| !l.is_empty()).collect();
        headers.sort_unstable();
        let host = address.replace("http://", "host: ").replace("/latest", "");
        assert_eq!(headers, ["accept: */*", &host, "user-agent: voice-bridge"]);

        // GitHub giả đã đóng: câu trả lời này chỉ có thể tới từ tệp.
        assert_eq!(look(&file, &address).as_deref(), Some("999.0.0"));
    }

    #[test]
    fn being_offline_is_silent_and_asked_again() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("newest-version");
        assert_eq!(look(&file, "http://127.0.0.1:1/latest"), None);
        assert!(is_due(&file));
    }

    #[test]
    fn no_release_yet_is_not_asked_again_today() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("newest-version");
        let (address, _served) = github("404 Not Found", r#"{"message":"Not Found"}"#);
        assert_eq!(look(&file, &address), None);
        assert!(!is_due(&file));
    }

    #[test]
    fn it_asks_again_after_a_day_or_when_the_clock_went_back() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("newest-version");
        std::fs::write(&file, "").unwrap();
        let now = SystemTime::now();
        let hour = Duration::from_secs(60 * 60);
        for (asked, due) in [
            (now - 23 * hour, false),
            (now - 25 * hour, true),
            (now + 9 * hour, true),
        ] {
            let opened = std::fs::File::options().write(true).open(&file).unwrap();
            opened.set_modified(asked).unwrap();
            assert_eq!(is_due(&file), due);
        }
    }

    #[test]
    fn only_a_real_newer_release_is_reported() {
        for (tag, found) in [
            ("v0.3.0", Some("0.3.0")),
            ("0.2.1\n", Some("0.2.1")),
            ("v0.2.0", None),
            ("v0.1.9", None),
            ("v0.3.0-beta.1", None),
            ("", None),
            ("<b>v9.9.9</b>", None),
        ] {
            assert_eq!(newer_than("0.2.0", tag).as_deref(), found, "{tag}");
        }
    }
}
