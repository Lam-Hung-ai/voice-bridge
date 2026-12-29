//! Cửa sổ của các trang chat: mở, ẩn, hiện, đóng, và nhớ cửa sổ nào của trang nào. Dùng chung cho engine và dòng lệnh.

use crate::browsers::{Browser, Launch};
use crate::client::Client;
use crate::config::{self, Config};
use crate::desktop::{self, ChatWindow, ChatWindows, DesktopError, WindowId};
use crate::settings::{ChatSource, private_replace};
use crate::turn::Fail;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::task::spawn_blocking;
use tokio::time::sleep;
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_core::sources::Site;

/// Trang chỉ mở micro khi cửa sổ thật sự được vẽ.
const NEEDS_FRAMES: &str = "gemini.google.com";
/// Trang nặng tải lần đầu mất chừng này.
const READY_LIMIT: Duration = Duration::from_secs(20);

/// Một trang chat, trong đúng trình duyệt và tài khoản người dùng đã chọn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    url: String,
    browser: Launch,
    profile: String,
}

impl Page {
    /// Theo tên trên dòng lệnh, trình duyệt lấy từ biến môi trường.
    pub fn named(site: &str) -> Result<Self, Fail> {
        let (browser, profile) = config::browser();
        let url = url_of(site)?.to_owned();
        Ok(Self {
            url,
            browser,
            profile,
        })
    }

    /// Theo cài đặt. `None`: trình duyệt đó không còn trên máy.
    pub fn chosen(source: &ChatSource, installed: &[Browser]) -> Option<Self> {
        let browser = installed.iter().find(|b| b.id == source.browser)?;
        // Tên profile đi vào dòng lệnh; trình duyệt không còn profile đó thì mở profile lạ là tạo ra một cái mới.
        let known = browser.profiles.iter().map(|p| &p.directory);
        let profile = known.into_iter().find(|d| **d == source.profile)?;
        Some(Self {
            url: source.site.url().to_owned(),
            browser: browser.into(),
            profile: profile.clone(),
        })
    }

    pub fn host(&self) -> &str {
        host_in(&self.url)
    }

    #[cfg(test)]
    pub fn at(host: &str, profile: &str) -> Self {
        Self {
            url: format!("https://{host}/"),
            browser: Launch::parse("browser"),
            profile: profile.to_owned(),
        }
    }
}

/// Một cửa sổ chat ta đã mở.
#[derive(Clone, Serialize, Deserialize)]
struct Opened {
    /// Trống là trình duyệt đang mở, chưa thấy cửa sổ.
    window: WindowId,
    /// Mã ngẫu nhiên nằm trong địa chỉ mở trang; extension đọc rồi gửi lại. Nhờ nó engine biết đúng là cửa sổ này: không phải cùng
    /// trang ở profile khác, cũng không phải chương trình khác giả làm extension.
    token: String,
}

#[derive(Clone)]
pub struct ChatPages {
    windows: Arc<dyn ChatWindows>,
    /// Nơi nhớ cửa sổ nào của trang nào, để lần sau còn ẩn hay đóng đúng cái đó.
    saved: PathBuf,
}

/// Mọi việc với cửa sổ có thể mất nhiều giây (mở trình duyệt), nên đều chạy ngoài luồng của engine.
impl ChatPages {
    pub fn new(windows: Arc<dyn ChatWindows>, config: &Config) -> Self {
        Self {
            windows,
            saved: config.pages_file(),
        }
    }

    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Self) -> Result<T, Fail> + Send + 'static,
    ) -> Result<T, Fail> {
        let this = self.clone();
        let done = spawn_blocking(move || work(&this)).await;
        done.map_err(|_| Fail::new(ErrorCode::Internal, "việc với cửa sổ chat bị ngắt"))?
    }

    /// Mở trang và nhớ cửa sổ của nó. Mở lần lượt: hai trang cùng lúc thì không biết cửa sổ nào của trang nào.
    pub async fn open(&self, page: Page, hidden: bool) -> Result<(), Fail> {
        self.run(move |this| {
            let host = page.host().to_owned();
            let token = new_token()?;
            let url = format!("{}#voice-bridge={token}", page.url);
            // Ghi mã trước khi mở: trang có thể nối về trước cả lúc ta thấy cửa sổ của nó.
            this.remember(&host, WindowId::new(), token.clone())?;
            let opened = this.windows.open_chat(&ChatWindow {
                url: &url,
                browser: &page.browser,
                profile: &page.profile,
                hidden,
                needs_frames: page.host() == NEEDS_FRAMES,
            });
            this.remember(&host, opened?, token)
        })
        .await
    }

    fn remember(&self, host: &str, window: WindowId, token: String) -> Result<(), Fail> {
        let mut known = self.known();
        known.insert(host.to_owned(), Opened { window, token });
        self.save(&known)
    }

    /// Mã ghép cặp của trang này, nếu ta đã mở nó.
    pub fn token_of(&self, host: &str) -> Option<String> {
        self.known().remove(host).map(|opened| opened.token)
    }

    /// Cửa sổ ta đã mở cho trang này còn đó không.
    pub async fn is_open(&self, host: &str) -> bool {
        let host = host.to_owned();
        let look = move |this: &Self| this.with(&host, |windows, w| Ok(windows.is_open(w)));
        self.run(look).await.ok().flatten().unwrap_or(false)
    }

    pub async fn show(&self, host: &str) -> Result<(), Fail> {
        let host = host.to_owned();
        let show = move |this: &Self| this.with(&host, |windows, w| windows.show_chat(w));
        self.run(show).await.map(drop)
    }

    pub async fn hide(&self, host: &str) -> Result<(), Fail> {
        let host = host.to_owned();
        let frames = host == NEEDS_FRAMES;
        let hide = move |this: &Self| this.with(&host, |windows, w| windows.hide_chat(w, frames));
        self.run(hide).await.map(drop)
    }

    /// `None`: không phải cửa sổ do ta mở, nên không có gì để gửi phím tới.
    pub async fn press_key(&self, host: &str, key: &str) -> Result<Option<()>, Fail> {
        let (host, key) = (host.to_owned(), key.to_owned());
        self.run(move |this| this.with(&host, |windows, w| windows.press_key(w, &key)))
            .await
    }

    fn with<T>(
        &self,
        host: &str,
        work: impl FnOnce(&dyn ChatWindows, &WindowId) -> desktop::Result<T>,
    ) -> Result<Option<T>, Fail> {
        let known = self.known();
        let done = known.get(host).map(|o| work(&*self.windows, &o.window));
        Ok(done.transpose()?)
    }

    pub async fn close(&self, hosts: Vec<String>) -> Result<Vec<String>, Fail> {
        self.run(move |this| this.close_now(hosts)).await
    }

    /// Đóng mọi cửa sổ chat đã mở.
    pub fn close_all(&self) -> Result<Vec<String>, Fail> {
        self.close_now(self.known().into_keys().collect())
    }

    /// Trả về tên miền đã đóng.
    fn close_now(&self, hosts: Vec<String>) -> Result<Vec<String>, Fail> {
        let mut known = self.known();
        let mut closed = Vec::new();
        for host in hosts {
            if let Some(opened) = known.remove(&host) {
                match self.windows.close_chat(&opened.window) {
                    // Người dùng đã tự đóng cửa sổ này rồi: vẫn phải đóng nốt các cửa sổ còn lại.
                    Err(DesktopError::Refused(why)) => log::info!("{host}: {why}"),
                    done => done?,
                }
                closed.push(host);
            }
        }
        self.save(&known)?;
        if !known.contains_key(NEEDS_FRAMES) {
            self.windows.release_hidden()?;
        }
        Ok(closed)
    }

    fn known(&self) -> BTreeMap<String, Opened> {
        std::fs::read(&self.saved)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    /// Có mã ghép cặp trong đó, nên chỉ chủ tài khoản đọc được.
    fn save(&self, known: &BTreeMap<String, Opened>) -> Result<(), Fail> {
        let saved = private_replace(&self.saved, |file| {
            serde_json::to_writer(file, known).map_err(io::Error::from)
        });
        saved.map_err(|e| {
            Fail::new(
                ErrorCode::Internal,
                format!("không nhớ được cửa sổ đã mở: {e}"),
            )
        })
    }
}

/// 128 bit, dạng hex: đi vào địa chỉ trang nên chỉ gồm chữ và số.
fn new_token() -> Result<String, Fail> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|e| {
        let why = format!("hệ điều hành không cho số ngẫu nhiên: {e}");
        Fail::new(ErrorCode::Internal, why)
    })?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

// ---------- dòng lệnh ----------

pub enum Progress {
    AlreadyOpen,
    Failed(Fail),
    Ready,
    /// Mở được nhưng chưa thấy nút đọc chính tả.
    NotReady,
}

/// `vbctl open`: mở các trang rồi đợi chúng dùng được. `on_progress` được gọi khi biết thêm về một trang.
pub async fn open_and_wait(
    client: &Client,
    pages: &ChatPages,
    sites: &[&str],
    mut on_progress: impl FnMut(&str, Progress),
) -> Result<(), Fail> {
    let before = client.ask("status", None, None).await?;
    let hidden = !config::keep_visible();
    let mut waiting = Vec::new();
    for site in sites {
        let page = Page::named(site)?;
        let host = page.host().to_owned();
        if before["tab"][&host].is_null() {
            if let Err(e) = pages.open(page, hidden).await {
                on_progress(site, Progress::Failed(e));
            }
        } else {
            on_progress(site, Progress::AlreadyOpen);
            if hidden && host == NEEDS_FRAMES {
                pages.hide(&host).await?;
            }
        }
        waiting.push((*site, host));
    }
    // Báo ngay trang nào chưa dùng được, đừng để tới lúc nói mới biết.
    let end = Instant::now() + READY_LIMIT;
    loop {
        let status = client.ask("status", None, None).await?;
        let ready = |host: &str| status["tab"][host]["start"].is_string();
        if waiting.iter().all(|(_, h)| ready(h)) || Instant::now() > end {
            for (site, host) in waiting {
                let state = if ready(&host) {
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

/// `vbctl close`: đóng các trang này; không nêu trang nào thì đóng hết.
pub fn close(pages: &ChatPages, sites: &[&str]) -> Result<Vec<String>, Fail> {
    if sites.is_empty() {
        return pages.close_all();
    }
    let host = |s: &&str| url_of(s).map(|url| host_in(url).to_owned());
    pages.close_now(sites.iter().map(host).collect::<Result<_, _>>()?)
}

/// Chỉ bốn trang đã biết, và trang mô phỏng trên chính máy này khi thử.
fn url_of(site: &str) -> Result<&str, Fail> {
    Site::parse(site)
        .map(Site::url)
        .or_else(|| is_test_page(site).then_some(site))
        .ok_or_else(|| Fail::new(ErrorCode::BadCommand, format!("không biết trang {site}")))
}

/// `http://<tên>.localhost:<cổng>/<đường dẫn>`, giống `url_of` trong `voice_bridge.py`.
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

pub(crate) fn host_in(url: &str) -> &str {
    let rest = url.split("://").nth(1).unwrap_or(url);
    rest.split(['/', ':', '#']).next().unwrap_or(rest)
}

/// Trang mô phỏng để thử, hoặc `None` khi mở trang chat thật. Xem `VOICE_BRIDGE_SITES`.
pub fn pages_named(sites: &str) -> Vec<Page> {
    let named = |site| Page::named(site).inspect_err(|e| log::warn!("bỏ qua {site}: {e}"));
    let pages = sites.split_whitespace();
    pages.filter_map(|site| named(site).ok()).collect()
}

/// Các trang người dùng đã chọn, nguồn chính đứng đầu. Mỗi trang chỉ dùng một tài khoản.
pub fn pages_chosen(sources: &[ChatSource], installed: &[Browser]) -> Vec<Page> {
    let mut pages: Vec<Page> = Vec::new();
    for source in sources {
        match Page::chosen(source, installed) {
            Some(page) if pages.iter().all(|p| p.host() != page.host()) => pages.push(page),
            Some(_) => {}
            None => log::warn!(
                "{}: không còn thấy trình duyệt hoặc tài khoản đã chọn",
                source.site.name()
            ),
        }
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browsers::{BrowserId, Profile};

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

    /// Mở một profile không có thật thì trình duyệt tạo ra một profile trống, người dùng không hiểu vì sao phải đăng nhập lại.
    #[test]
    fn a_page_is_opened_only_where_its_browser_and_profile_still_exist() {
        let installed = [Browser {
            id: BrowserId::Brave,
            program: "/usr/bin/brave".into(),
            profiles: vec![Profile {
                directory: "Profile 1".into(),
                name: "Cá nhân".into(),
                ..Profile::default()
            }],
        }];
        let source = |site, browser, profile: &str| ChatSource {
            site,
            browser,
            profile: profile.into(),
        };
        let chosen = [
            source(Site::Grok, BrowserId::Chrome, "Default"),
            source(Site::Gemini, BrowserId::Brave, "Profile 1"),
            source(Site::Claude, BrowserId::Brave, "Profile 9"),
            source(Site::ChatGpt, BrowserId::Brave, "Profile 1"),
            source(Site::Gemini, BrowserId::Brave, "Profile 1"),
        ];
        let pages = pages_chosen(&chosen, &installed);
        let hosts: Vec<&str> = pages.iter().map(Page::host).collect();
        assert_eq!(hosts, ["gemini.google.com", "chatgpt.com"]);
        assert_eq!(pages[0].browser.program, PathBuf::from("/usr/bin/brave"));
        assert_eq!(pages[0].profile, "Profile 1");
    }
}
