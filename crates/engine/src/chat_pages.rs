//! Mở và đóng cửa sổ của các trang chat. Dùng chung cho `vbctl` và ứng dụng.

use crate::client::Client;
use crate::config::{self, Config};
use crate::desktop::{ChatWindow, ChatWindows, WindowId};
use crate::turn::Fail;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::task::spawn_blocking;
use tokio::time::sleep;
use voice_bridge_core::error_code::ErrorCode;

const URLS: [(&str, &str); 4] = [
    ("chatgpt", "https://chatgpt.com/"),
    ("gemini", "https://gemini.google.com/app"),
    ("claude", "https://claude.ai/new"),
    ("grok", "https://grok.com/"),
];
/// Trang chỉ mở micro khi cửa sổ thật sự được vẽ.
const NEEDS_FRAMES: &str = "gemini.google.com";
/// Trang nặng tải lần đầu mất chừng này.
const READY_LIMIT: Duration = Duration::from_secs(20);

pub enum Progress {
    AlreadyOpen,
    Failed(Fail),
    Ready,
    /// Mở được nhưng chưa thấy nút đọc chính tả.
    NotReady,
}

pub struct ChatPages {
    client: Client,
    windows: Arc<dyn ChatWindows>,
    /// Nơi nhớ cửa sổ nào của trang nào, để lần sau còn ẩn hay đóng đúng cái đó.
    saved: PathBuf,
}

impl ChatPages {
    pub fn new(client: Client, windows: Arc<dyn ChatWindows>, config: &Config) -> Self {
        Self {
            client,
            windows,
            saved: config.windows_file(),
        }
    }

    /// Mở các trang rồi đợi chúng dùng được. `on_progress` được gọi khi biết thêm về một trang.
    pub async fn open(
        &self,
        sites: &[&str],
        mut on_progress: impl FnMut(&str, Progress),
    ) -> Result<(), Fail> {
        let before = self.client.ask("status", None, None).await?;
        let hidden = !config::keep_visible();
        let mut known = self.known();
        let mut waiting = Vec::new();
        for site in sites {
            let url = url_of(site)?;
            let host = host_in(url);
            waiting.push((*site, host));
            if before["tab"][host].is_null() {
                match self.open_window(url, hidden).await {
                    Ok(window) => {
                        known.insert(host.to_owned(), window);
                        self.save(&known)?;
                    }
                    Err(e) => on_progress(site, Progress::Failed(e)),
                }
                continue;
            }
            on_progress(site, Progress::AlreadyOpen);
            if let Some(w) = known.get(host).filter(|_| hidden && host == NEEDS_FRAMES) {
                self.windows.hide_chat(w, true)?;
            }
        }
        // Báo ngay trang nào chưa dùng được, đừng để tới lúc nói mới biết.
        let end = Instant::now() + READY_LIMIT;
        loop {
            let status = self.client.ask("status", None, None).await?;
            let ready = |host: &str| status["tab"][host]["start"].is_string();
            if waiting.iter().all(|(_, h)| ready(h)) || Instant::now() > end {
                for (site, host) in waiting {
                    let state = if ready(host) {
                        Progress::Ready
                    } else {
                        Progress::NotReady
                    };
                    on_progress(site, state);
                }
                return Ok(());
            }
            sleep(Duration::from_millis(300)).await;
        }
    }

    /// Mở trình duyệt có thể mất nhiều giây, nên không chạy trên luồng đang lo việc khác.
    async fn open_window(&self, url: &str, hidden: bool) -> Result<WindowId, Fail> {
        let (windows, url) = (Arc::clone(&self.windows), url.to_owned());
        let opened = spawn_blocking(move || {
            let (browser, profile) = config::browser();
            windows.open_chat(&ChatWindow {
                url: &format!("{url}#webstt"),
                browser: browser.as_deref(),
                profile: &profile,
                hidden,
                needs_frames: host_in(&url) == NEEDS_FRAMES,
            })
        });
        let stopped = |_| Fail::new(ErrorCode::Internal, "việc mở cửa sổ bị ngắt");
        Ok(opened.await.map_err(stopped)??)
    }

    /// Đóng các trang này; không nêu trang nào thì đóng hết. Trả về tên miền đã đóng.
    pub fn close(&self, sites: &[&str]) -> Result<Vec<String>, Fail> {
        let mut known = self.known();
        let hosts: Vec<String> = if sites.is_empty() {
            known.keys().cloned().collect()
        } else {
            let host = |s: &&str| url_of(s).map(|u| host_in(u).to_owned());
            sites.iter().map(host).collect::<Result<_, _>>()?
        };
        let mut closed = Vec::new();
        for host in hosts {
            if let Some(window) = known.remove(&host) {
                self.windows.close_chat(&window)?;
                closed.push(host);
            }
        }
        self.save(&known)?;
        if !known.contains_key(NEEDS_FRAMES) {
            self.windows.release_hidden()?;
        }
        Ok(closed)
    }

    fn known(&self) -> BTreeMap<String, WindowId> {
        std::fs::read(&self.saved)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    fn save(&self, known: &BTreeMap<String, WindowId>) -> Result<(), Fail> {
        let known: serde_json::Map<String, Value> = known
            .iter()
            .map(|(host, window)| (host.clone(), Value::from(window.as_str())))
            .collect();
        std::fs::write(&self.saved, Value::Object(known).to_string()).map_err(|e| {
            Fail::new(
                ErrorCode::Internal,
                format!("không nhớ được cửa sổ đã mở: {e}"),
            )
        })
    }
}

/// Chỉ bốn trang đã biết, và trang mô phỏng trên chính máy này khi thử.
fn url_of(site: &str) -> Result<&str, Fail> {
    let known = URLS.iter().find(|(name, _)| *name == site);
    known
        .map(|(_, url)| *url)
        .or_else(|| is_test_page(site).then_some(site))
        .ok_or_else(|| Fail::new(ErrorCode::BadCommand, format!("không biết trang {site}")))
}

/// `http://<tên>.localhost:<cổng>/<đường dẫn>`, giống `url_of` trong `webstt.py`.
fn is_test_page(url: &str) -> bool {
    let parts = || {
        let (authority, path) = url.strip_prefix("http://")?.split_once('/')?;
        let (host, port) = authority.split_once(':')?;
        Some((host.strip_suffix(".localhost")?, port, path))
    };
    let only = |s: &str, extra: &str| {
        s.chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
    };
    parts().is_some_and(|(name, port, path)| {
        !name.is_empty() && only(name, "-") && port.parse::<u16>().is_ok() && only(path, "_.?=&-")
    })
}

fn host_in(url: &str) -> &str {
    let rest = url.split("://").nth(1).unwrap_or(url);
    rest.split(['/', ':', '#']).next().unwrap_or(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_sites_and_local_test_pages_can_be_opened() {
        assert_eq!(url_of("claude").unwrap(), "https://claude.ai/new");
        assert!(url_of("http://ws.localhost:8842/d.html?rec=ws&conn=150").is_ok());
        for bad in [
            "http://evil.com/",
            "https://claude.ai.evil.com/",
            "http://evil.com/.localhost:1/",
            "http://ws.localhost.evil.com:1/",
            "http://user@ws.localhost:1/",
            "http://.localhost:1/",
            "http://ws.localhost/",
            "--app=x",
        ] {
            assert!(url_of(bad).is_err(), "{bad}");
        }
    }
}
