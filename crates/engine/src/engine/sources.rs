//! Nguồn người dùng đã chọn: mở sẵn, mở lại khi nhấn phím mà trang đang đóng, đưa ra để đăng nhập, đóng khi bỏ chọn.
//!
//! Trang bị đóng thì không tự mở lại ngay: người dùng có thể vừa cố ý tắt trình duyệt. Đợi tới lần nói sau.

use super::pages::{microphone_blocked, usable};
use super::{Engine, State, flag, within};
use crate::Object;
use crate::chat_pages::Page;
use crate::turn::{Fail, Turn};
use serde_json::json;
use std::rc::Rc;
use std::time::{Duration, Instant};
use tokio::task::spawn_local;
use tokio::time::sleep;
use voice_bridge_core::error_code::ErrorCode;

/// Mở trình duyệt từ đầu rồi tải một trang nặng mất nhiều nhất chừng này.
/// Lâu hơn mà extension chưa nối về thì coi như trình duyệt đó chưa cài extension.
const OPENING: Duration = Duration::from_secs(20);
/// Extension đã chạy thì trang đang tải nối về trong chừng này.
const MAY_STILL_CONNECT: Duration = Duration::from_secs(4);
/// Trang nối được rồi còn cần chừng này để vẽ ra ô nhập. Quá thì là nó đang đòi đăng nhập.
const SETTLING: Duration = Duration::from_secs(12);
/// Trang đã mở từ trước mà vẫn chưa dùng được thì chỉ đợi chừng này: nó đang cần người dùng, không phải đang tải.
const ALREADY_OPEN: Duration = Duration::from_secs(4);
const LOOK: Duration = Duration::from_millis(100);
/// Đủ để trang trả lời câu hỏi lại, trước khi tin lần báo "chưa đăng nhập" cũ của nó.
const ANSWER: Duration = Duration::from_secs(1);
/// Tiện ích đặt xong quyền micro và trang báo lại trong chừng này. Quá thì là trình duyệt không cho.
const UNBLOCKING: Duration = Duration::from_secs(3);
/// Người dùng cần chừng này để đăng nhập; quá thì cứ để cửa sổ đó cho họ.
const SIGN_IN: Duration = Duration::from_secs(15 * 60);
/// Vừa đăng nhập xong, để người dùng kịp thấy là đã vào được rồi mới ẩn.
const BEFORE_HIDING: Duration = Duration::from_secs(1);

/// Trang mở lâu hơn chừng này thì tải lại lúc rảnh: trang chat chạy nhiều ngày liền có thể cũ, phình bộ nhớ, hoặc đã hết đăng nhập mà
/// không ai hay. Tải lại sẵn thì tới lúc nói đã biết là có dùng được không.
const STALE: Duration = Duration::from_secs(12 * 3600);
/// Không ai nói gì trong chừng này mới coi là rảnh.
const IDLE: Duration = Duration::from_secs(10 * 60);
pub const CHECK_STALE: Duration = Duration::from_secs(5 * 60);

impl State {
    pub(super) fn tab(&self, host: &str) -> Option<&Object> {
        self.tabs
            .iter()
            .find(|(h, _)| h == host)
            .map(|(_, tab)| tab)
    }

    fn ready(&self, host: &str) -> bool {
        self.tab(host).is_some_and(usable)
    }

    pub(super) fn some_page_is_ready(&self) -> bool {
        self.tabs.iter().any(|(_, tab)| usable(tab))
    }

    pub(super) fn chosen_hosts(&self) -> Vec<String> {
        self.chosen.iter().map(|p| p.host().to_owned()).collect()
    }

    /// Ta vừa mở trang này và nó chưa tải xong.
    pub(super) fn is_opening(&self, host: &str) -> bool {
        let loaded = self.tab(host).is_some_and(|tab| !tab.is_empty());
        let limit = if loaded { SETTLING } else { OPENING };
        within(self.opening.get(host), limit) && !self.ready(host)
    }

    /// Ta đã mở cửa sổ này đủ lâu mà không ai nối về.
    pub(super) fn lacks_extension(&self, host: &str) -> bool {
        let opened = self.opening.get(host);
        self.tab(host).is_none() && opened.is_some_and(|t| t.elapsed() >= OPENING)
    }

    /// Có trang nào đang trên đường tới không, dù do ta mở, trang tự tải lại, hay extension đang nối lại.
    fn some_page_is_coming(&self) -> bool {
        let just_now = Duration::from_secs(15);
        let opened = self.chosen.iter().any(|p| self.is_opening(p.host()));
        let reloading = self.reloading.values().any(|t| t.elapsed() < just_now);
        opened || reloading || within(self.lost.as_ref(), just_now)
    }
}

impl Engine {
    #[cfg(test)]
    pub fn chosen_pages(&self) -> Vec<Page> {
        self.state.borrow().chosen.clone()
    }

    pub fn set_up(&self, done: bool) {
        self.state.borrow_mut().set_up = done;
    }

    /// Dùng danh sách nguồn mới: đóng cửa sổ của nguồn đã bỏ hoặc đã đổi tài khoản, rồi mở nguồn còn thiếu.
    pub async fn choose_sources(self: &Rc<Self>, pages: Vec<Page>) {
        let dropped: Vec<String> = {
            let mut s = self.state.borrow_mut();
            let old = std::mem::replace(&mut s.chosen, pages);
            let chosen = s.chosen_hosts();
            s.dropped
                .extend(old.iter().map(|page| page.host().to_owned()));
            s.dropped.retain(|host| !chosen.contains(host));
            let gone = old.iter().filter(|page| !s.chosen.contains(page));
            gone.map(|page| page.host().to_owned()).collect()
        };
        self.changed.notify_one();
        self.tell_microphone_sites();
        if !dropped.is_empty() {
            let _one_at_a_time = self.windows_in_use.lock().await;
            if let Err(e) = self.pages.close(dropped).await {
                log::warn!("chưa đóng được trang đã bỏ chọn: {e}");
            }
        }
        self.open_missing().await;
    }

    /// Mở các nguồn đã chọn mà đang đóng, lần lượt từ nguồn chính.
    pub async fn open_missing(self: &Rc<Self>) {
        let _one_at_a_time = self.windows_in_use.lock().await;
        let hosts = self.state.borrow().chosen_hosts(); // tách riêng: viết thẳng vào `for` thì mượn suốt cả vòng lặp
        for host in hosts {
            let page = {
                let s = self.state.borrow();
                let page = s.chosen.iter().find(|p| p.host() == host).cloned();
                page.filter(|_| s.tab(&host).is_none())
            };
            let Some(page) = page else {
                continue; // đang mở, hoặc vừa bị bỏ chọn
            };
            // Cửa sổ còn đó mà chưa nối: đang tải, hoặc extension chưa cài. Mở thêm cái nữa cũng vậy thôi.
            if !self.pages.is_open(&host).await {
                self.open_page(page, true).await;
            } else if !self.state.borrow().opening.contains_key(&host) {
                self.set_opening(&host, true); // cửa sổ từ lần chạy trước
                spawn_local(Rc::clone(self).watch_for_extension(host));
            }
        }
    }

    /// Extension vừa nối tới mà chưa có trang nào: nó vừa được cài, hoặc trình duyệt vừa bật và mở trang trước khi nạp xong nó.
    /// Extension không vào được trang đã mở từ trước, nên phải mở lại các trang đó.
    pub(super) async fn reopen_without_extension(self: Rc<Self>) {
        let unconnected = || {
            let s = self.state.borrow();
            let opened = |host: &String| s.tab(host).is_none() && s.opening.contains_key(host);
            let hosts: Vec<String> = s.chosen_hosts().into_iter().filter(opened).collect();
            let surely = hosts.iter().all(|host| s.lacks_extension(host));
            (hosts, surely)
        };
        let (hosts, surely) = unconnected();
        if hosts.is_empty() {
            return;
        }
        if !surely {
            sleep(MAY_STILL_CONNECT).await;
        }
        let (hosts, _) = unconnected();
        for host in &hosts {
            log::info!("{host}: mở trước khi có tiện ích, mở lại");
            self.set_opening(host, false);
        }
        if !hosts.is_empty() {
            let _one_at_a_time = self.windows_in_use.lock().await;
            if let Err(e) = self.pages.close(hosts).await {
                log::warn!("chưa đóng được trang để mở lại: {e}");
            }
        }
        self.open_missing().await;
    }

    async fn open_page(self: &Rc<Self>, page: Page, hidden: bool) {
        let host = page.host().to_owned();
        log::info!("{host}: đang mở");
        self.set_opening(&host, true);
        match self.pages.open(page, hidden).await {
            Ok(()) => drop(spawn_local(Rc::clone(self).watch_for_extension(host))),
            Err(e) => {
                log::warn!("{host}: không mở được: {e}");
                self.set_opening(&host, false);
                self.state.borrow_mut().not_opened = Some(e);
            }
        }
    }

    /// Trang không nối về thì nói ra, cho tới khi nó nối được hoặc người dùng đóng cửa sổ đó.
    async fn watch_for_extension(self: Rc<Self>, host: String) {
        sleep(OPENING).await;
        self.changed.notify_one();
        while self.state.borrow().lacks_extension(&host) {
            if !self.pages.is_open(&host).await {
                return self.set_opening(&host, false);
            }
            sleep(LOOK * 20).await;
        }
    }

    fn set_opening(&self, host: &str, opening: bool) {
        let mut s = self.state.borrow_mut();
        if opening {
            s.not_opened = None;
            s.opening.insert(host.to_owned(), Instant::now());
        } else {
            s.opening.remove(host);
        }
        self.changed.notify_one();
    }

    /// Như thể các trang đã mở từ lâu.
    #[cfg(test)]
    pub fn age_openings(&self) {
        for at in self.state.borrow_mut().opening.values_mut() {
            *at -= OPENING;
        }
    }

    #[cfg(test)]
    pub fn last_used_at(&self, at: Instant) {
        self.state.borrow_mut().last_used = Some(at);
    }

    /// Các trang cho một lượt. `None`: chưa trang nào dùng được, nhưng mở được, nên cứ nghe trước rồi đợi trang sau.
    pub(super) fn plan_or_open(&self, site: Option<&str>) -> Result<Option<Vec<String>>, Fail> {
        let plan = self.plan(site);
        let can_open = {
            let s = self.state.borrow();
            site.is_none() && !s.chosen.is_empty() && !s.some_page_is_ready()
        };
        match plan {
            Ok(_) if can_open => Ok(None),
            Err(e) if can_open && !needs_the_user(&e) => Ok(None),
            plan => plan.map(Some),
        }
    }

    /// Mở trang rồi đợi trang đầu tiên dùng được. Tiếng vẫn được thu trong lúc đó, nên không mất lời nào.
    pub(super) async fn wait_for_a_page(self: &Rc<Self>, t: &Turn) -> Result<Vec<String>, Fail> {
        let main = self.state.borrow().chosen_hosts().into_iter().next();
        self.set_waiting_for(main);
        let plan = self.first_ready_page(t).await;
        self.set_waiting_for(None);
        plan
    }

    fn set_waiting_for(&self, host: Option<String>) {
        self.state.borrow_mut().waiting_for = host;
        self.changed.notify_one();
    }

    async fn first_ready_page(self: &Rc<Self>, t: &Turn) -> Result<Vec<String>, Fail> {
        let this = Rc::clone(self);
        let opener = spawn_local(async move { this.open_missing().await });
        for host in self.state.borrow().tabs.iter().map(|(host, _)| host) {
            self.probe(host);
        }
        let begun = Instant::now();
        loop {
            if t.cancelled.get() {
                return Err(super::cancelled());
            }
            if t.recording.borrow().closed() && !t.recording.borrow().has_speech() {
                return Err(super::nothing_said());
            }
            let plan = self.plan(None);
            let (ready, coming) = {
                let s = self.state.borrow();
                (s.some_page_is_ready(), s.some_page_is_coming())
            };
            if ready || plan.as_ref().is_err_and(needs_the_user) {
                return plan;
            }
            let refused = self.state.borrow().not_opened.is_some();
            if opener.is_finished() && !coming && refused {
                return Err(self.why_no_page(plan)); // không mở nổi thì đợi cũng vậy
            }
            let limit = if opener.is_finished() && !coming {
                ALREADY_OPEN
            } else {
                OPENING
            };
            if begun.elapsed() > limit
                || (begun.elapsed() > ANSWER && self.needs_the_user_first().is_some())
            {
                return Err(self.why_no_page(plan));
            }
            sleep(LOOK).await;
        }
    }

    /// Các nguồn, và lý do của nguồn chính, khi **mọi** nguồn đều đã báo là chưa đăng nhập hoặc bị chặn micro. Còn trang dùng được, hay
    /// còn nguồn chưa nối về, thì không.
    fn needs_the_user_first(&self) -> Option<(Vec<String>, Fail)> {
        let s = self.state.borrow();
        if s.some_page_is_ready() {
            return None;
        }
        let mut hosts = s.chosen_hosts();
        if hosts.is_empty() {
            hosts = s.tabs.iter().map(|(host, _)| host.clone()).collect();
        }
        let why = |host: &String| s.tab(host).and_then(what_the_user_must_do);
        let reasons: Option<Vec<Fail>> = hosts.iter().map(why).collect();
        let main = reasons?.into_iter().next()?;
        Some((hosts, main))
    }

    /// Chưa đăng nhập hay bị chặn micro thì thu tiếng cũng không gửi được đi đâu: báo ngay lúc nhấn phím, đừng để người dùng nói hết câu.
    /// Hỏi lại các trang luôn: vừa đăng nhập mà trang không tải lại thì lần nhấn sau dùng được.
    pub(super) fn some_page_must_work(&self) -> Result<(), Fail> {
        let Some((hosts, why)) = self.needs_the_user_first() else {
            return Ok(());
        };
        for host in &hosts {
            self.probe(host);
        }
        Err(why)
    }

    fn why_no_page(&self, plan: Result<Vec<String>, Fail>) -> Fail {
        let s = self.state.borrow();
        if s.tabs.is_empty() {
            let refused = s.not_opened.clone();
            return refused.or(plan.err()).unwrap_or_else(|| {
                let why = "đã mở trang nhưng tiện ích chưa kết nối";
                Fail::new(ErrorCode::ExtensionNotConnected, why)
            });
        }
        if let Some(why) = (s.tabs.iter()).find_map(|(_, tab)| what_the_user_must_do(tab)) {
            return why;
        }
        let why = "không thấy nút đọc chính tả: có hộp thoại che, hoặc trang đã đổi giao diện";
        Fail::new(ErrorCode::PageNotReady, why)
    }

    /// Tải lại trang cũ nhất, mỗi lần một trang, để lúc nào cũng còn trang khác dùng được. Gọi mỗi [`CHECK_STALE`].
    pub fn refresh_a_stale_page(&self, now: Instant) {
        let host = {
            let s = self.state.borrow();
            let busy = s.recording.is_some() || s.attempt.is_some() || !s.unfinished.is_empty();
            let since = |at: Instant| now.saturating_duration_since(at);
            if busy || s.last_used.is_some_and(|at| since(at) < IDLE) {
                return;
            }
            let ready = s.loaded.iter().filter(|(host, _)| s.ready(host));
            let stale = ready.filter(|(_, at)| since(**at) > STALE);
            stale
                .min_by_key(|(_, at)| **at)
                .map(|(host, _)| host.clone())
        };
        let Some(host) = host else { return };
        log::info!("{host}: mở đã lâu, tải lại");
        self.send(&host, json!({"type": "refresh"}));
        // Trang có thể từ chối vì đang có chữ gõ dở. Coi như đã tải lại, để không hỏi dồn; lần sau là sau từng ấy giờ nữa.
        self.state.borrow_mut().loaded.insert(host, now);
    }

    /// Đưa cửa sổ của một nguồn ra để người dùng đăng nhập. Đăng nhập xong thì tự ẩn.
    pub(super) async fn show_source(self: &Rc<Self>, host: &str) -> Result<(), Fail> {
        let page = {
            let s = self.state.borrow();
            if s.ready(host) {
                return Ok(());
            }
            s.chosen.iter().find(|p| p.host() == host).cloned()
        };
        let not_chosen = || Fail::new(ErrorCode::NoChatPage, format!("chưa chọn trang {host}"));
        let page = page.ok_or_else(not_chosen)?;
        let _one_at_a_time = self.windows_in_use.lock().await;
        if self.pages.is_open(host).await {
            self.pages.show(host).await?;
        } else {
            self.set_opening(host, true);
            let opened = self.pages.open(page, false).await;
            opened.inspect_err(|_| self.set_opening(host, false))?;
        }
        let (this, host) = (Rc::clone(self), host.to_owned());
        spawn_local(async move { this.hide_when_ready(&host).await });
        Ok(())
    }

    /// Người dùng bấm "Cho phép micro" cho một trang đang bị chặn. Chỉ khi họ bấm: tự làm là đè lên lựa chọn của họ trong trình duyệt.
    pub(super) async fn unblock_microphone(&self, host: &str) -> Result<(), Fail> {
        let blocked = || self.state.borrow().tab(host).map(microphone_blocked);
        if blocked().is_none() {
            let why = format!("trang {host} đang đóng");
            return Err(Fail::new(ErrorCode::NoChatPage, why));
        }
        self.send(host, json!({"type": "allowMicrophone", "byUser": true}));
        let begun = Instant::now();
        while blocked() == Some(true) {
            if begun.elapsed() > UNBLOCKING {
                let why = "trình duyệt vẫn chặn micro, có thể do quy định của tổ chức quản lý máy";
                return Err(Fail::new(ErrorCode::PageMicrophoneBlocked, why));
            }
            sleep(LOOK).await;
        }
        Ok(())
    }

    /// Trang chỉ tự báo tình trạng lúc vừa tải. Đăng nhập xong hay đóng hộp thoại mà trang không tải lại thì phải hỏi nó.
    fn probe(&self, host: &str) {
        self.send(host, json!({"type": "probe"}));
    }

    async fn hide_when_ready(&self, host: &str) {
        let begun = Instant::now();
        while !self.state.borrow().ready(host) {
            if begun.elapsed() > SIGN_IN || !self.pages.is_open(host).await {
                return;
            }
            self.probe(host);
            sleep(LOOK * 10).await;
        }
        sleep(BEFORE_HIDING).await;
        if let Err(e) = self.pages.hide(host).await {
            log::warn!("{host}: chưa ẩn lại được: {e}");
        }
    }
}

/// Việc chỉ người dùng làm được trên trang này.
fn what_the_user_must_do(tab: &Object) -> Option<Fail> {
    if flag(tab, "signIn") {
        let why = "trang chat đang đòi đăng nhập";
        return Some(Fail::new(ErrorCode::SignInNeeded, why));
    }
    let why = "trình duyệt đang chặn micro của trang chat";
    microphone_blocked(tab).then(|| Fail::new(ErrorCode::PageMicrophoneBlocked, why))
}

/// Mở thêm trang cũng không giúp gì: phải cập nhật hoặc bấm đồng ý.
fn needs_the_user(e: &Fail) -> bool {
    matches!(
        e.code,
        ErrorCode::ExtensionOutdated | ErrorCode::AppOutdated | ErrorCode::ConsentNeeded
    )
}
