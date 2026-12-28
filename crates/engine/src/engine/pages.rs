//! Trang chat và extension: kết nối nào giữ trang nào, trang nào dùng được, chọn trang cho một lượt.

use super::{Engine, flag, number, text, within};
use crate::Object;
use crate::turn::{Attempt, Fail};
use serde_json::{Value, json};
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::spawn_local;
use tokio::time::timeout;
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_core::sources::{COOLDOWN, Candidate, host_of, plan};

/// Phiên bản giao thức với extension. Chỉ tăng khi đổi theo cách làm bản cũ hỏng; phiên bản extension thì đổi tự do.
///
/// 2: extension phải gửi lại mã ghép cặp của từng trang.
pub(super) const PROTOCOL: u64 = 3;

/// Trang có ô nhập, nút đọc chính tả, và không bị chặn micro.
pub(super) fn usable(tab: &Object) -> bool {
    flag(tab, "ready") && !text(tab, "start").is_empty() && !microphone_blocked(tab)
}

/// Người dùng, hay cài đặt của trình duyệt, đã chặn micro của trang: nút đọc chính tả bấm được mà không thu được gì.
pub(super) fn microphone_blocked(tab: &Object) -> bool {
    text(tab, "mic") == "denied"
}

impl Engine {
    pub fn connected(&self, tx: UnboundedSender<String>) -> u64 {
        let mut s = self.state.borrow_mut();
        s.seq += 1;
        let id = s.seq;
        let _ = tx.send(json!({"type": "words", "words": self.config.words}).to_string());
        s.conns.insert(id, tx);
        self.changed.notify_one();
        id
    }

    pub fn disconnected(&self, id: u64) {
        self.changed.notify_one();
        let mut s = self.state.borrow_mut();
        s.conns.remove(&id);
        let mine: Vec<String> = s
            .owner
            .iter()
            .filter(|(_, c)| **c == id)
            .map(|(h, _)| h.clone())
            .collect();
        for h in &mine {
            s.drop_tab(h);
        }
        if !mine.is_empty() {
            s.lost = Some(Instant::now());
        }
        if let Some(a) = s.attempt.as_ref().filter(|a| mine.contains(&a.host)) {
            a.lost("mất kết nối với tiện ích");
        }
    }

    /// Cho tiện ích biết những trang đang dùng, để nó trả lại quyền micro của trang đã bỏ. Chỉ kết nối đang giữ một trang đã khớp mã
    /// mới được biết. Chưa chọn trang nào (`vbctl serve`) thì không nói gì, kẻo nó trả lại hết.
    pub(super) fn tell_microphone_sites(&self) {
        let s = self.state.borrow();
        if s.chosen.is_empty() {
            return;
        }
        // Trang mở bằng `vbctl open` cũng đang dùng, dù không nằm trong danh sách đã chọn.
        let open = s.tabs.iter().map(|(host, _)| host.clone());
        let mut hosts: Vec<String> = s.chosen_hosts().into_iter().chain(open).collect();
        hosts.retain(|host| !s.dropped.contains(host));
        let message = json!({"type": "microphoneSites", "hosts": hosts}).to_string();
        let holding = s.conns.iter();
        for (_, tx) in holding.filter(|(id, _)| s.owner.values().any(|c| c == *id)) {
            let _ = tx.send(message.clone());
        }
    }

    pub fn ping(&self) {
        for tx in self.state.borrow().conns.values() {
            let _ = tx.send(r#"{"type":"ping"}"#.into());
        }
    }

    /// Trang không còn kết nối thì tin bị bỏ; `disconnected` đã báo lỗi cho lượt đang chạy.
    pub(super) fn send(&self, host: &str, mut message: Value) {
        let s = self.state.borrow();
        if let Some(tx) = s.owner.get(host).and_then(|c| s.conns.get(c)) {
            message["host"] = json!(host);
            message["tab"] = json!(s.tokens.get(host)); // một profile có thể mở cùng trang ở hai cửa sổ
            let _ = tx.send(message.to_string());
        }
    }

    /// Đúng là cửa sổ ta đã mở cho trang này. `vbctl open` ghi mã từ tiến trình khác, nên gặp mã lạ thì đọc lại tệp.
    fn admits(&self, host: &str, token: &str) -> bool {
        let same = |known: Option<&String>| known.is_some_and(|known| known == token);
        if token.is_empty() || same(self.state.borrow().tokens.get(host)) {
            return !token.is_empty();
        }
        let saved = self.pages.token_of(host);
        let admitted = same(saved.as_ref());
        if let Some(saved) = saved.filter(|_| admitted) {
            self.state
                .borrow_mut()
                .tokens
                .insert(host.to_owned(), saved);
        } else {
            log::info!("{host}: bỏ qua một trang không phải do ứng dụng mở");
        }
        admitted
    }

    /// Mã của trang này, như thể chính ta đã mở nó.
    #[cfg(test)]
    pub fn pair(&self, host: &str) -> String {
        self.pages.token_of(host).unwrap_or_else(|| {
            let token = format!("mã của {host}");
            let mut s = self.state.borrow_mut();
            s.tokens.insert(host.to_owned(), token.clone());
            token
        })
    }

    fn owns(&self, conn: u64, host: &str) -> bool {
        self.state.borrow().owner.get(host) == Some(&conn)
    }

    pub fn on_message(self: &Rc<Self>, conn: u64, m: Object) {
        let host = text(&m, "host").to_owned();
        match text(&m, "type") {
            "tabs" => self.on_tabs(conn, &m),
            "info" if self.admits(&host, text(&m, "tab")) => {
                let mut s = self.state.borrow_mut();
                s.owner.insert(host.clone(), conn);
                let microphone = |tab: &Object| text(tab, "mic").to_owned();
                let (before, now) = (s.tab(&host).map(microphone), microphone(&m));
                if now == "granted" && before.is_some_and(|b| b == "prompt" || b == "denied") {
                    s.failed.remove(&host); // hỏng vì thiếu quyền, mà quyền vừa có
                }
                let tab = ["ready", "active", "start", "signIn", "mic", "visible"]
                    .map(|k| (k.to_owned(), m.get(k).cloned().unwrap_or(Value::Null)))
                    .into_iter()
                    .collect();
                s.set_tab(&host, tab);
                drop(s);
                self.tell_microphone_sites();
                // Hộp thoại xin quyền nằm trong cửa sổ ẩn, không ai thấy. Chỉ cửa sổ đã khớp mã mới được cấp: đuôi `#voice-bridge` trong
                // địa chỉ thì ai cũng gõ được. "denied" cũng hỏi: có thể Chrome tự chặn vì hộp thoại bị bỏ qua nhiều lần. Chỉ tiện ích
                // phân biệt được, và nó để yên trang do chính người dùng chặn.
                // Trang vừa bị bỏ chọn còn kịp báo "prompt" trước khi đóng, vì quyền vừa được trả lại: cấp nữa là phá mất việc đó.
                let dropped = self.state.borrow().dropped.contains(&host);
                if !dropped && (now == "prompt" || now == "denied") {
                    self.send(&host, json!({"type": "allowMicrophone"}));
                }
            }
            // Từ đây chỉ nghe đúng kết nối đang giữ trang: kẻ giả làm extension có thể đoán số lượt rồi gửi chữ của nó vào.
            _ if !self.owns(conn, &host) => return,
            "gone" if self.admits(&host, text(&m, "tab")) => {
                self.state.borrow_mut().drop_tab(&host);
                if let Some(a) = self.attempt_on(&host) {
                    a.lost("tab đã đóng hoặc tải lại");
                }
            }
            "draft" => self.save_draft(&host, text(&m, "text")),
            "state" => log::info!("{}", text(&m, "state")),
            kind => {
                let mine = |a: &Rc<Attempt>| m.get("id") == Some(&json!(a.id));
                let Some(a) = self.attempt_on(&host).filter(mine) else {
                    return;
                };
                let progress = kind == "pos";
                self.on_attempt(&a, m);
                if progress {
                    return; // 50 tin mỗi giây: không đánh thức vòng điều khiển
                }
            }
        }
        self.changed.notify_one();
        if let Some(a) = &self.state.borrow().attempt {
            a.wake.notify_one();
        }
    }

    fn attempt_on(&self, host: &str) -> Option<Rc<Attempt>> {
        let current = self.state.borrow().attempt.clone();
        current.filter(|a| a.host == host)
    }

    fn on_tabs(self: &Rc<Self>, conn: u64, m: &Object) {
        let tabs = m.get("tabs").and_then(Value::as_array);
        let tabs = tabs.into_iter().flatten().filter_map(Value::as_object);
        let ours: Vec<&Object> = tabs
            .filter(|tab| self.admits(text(tab, "host"), text(tab, "token")))
            .collect();
        let mut s = self.state.borrow_mut();
        let hosts: Vec<String> = ours
            .into_iter()
            .map(|tab| text(tab, "host"))
            .filter(|h| !within(s.reloading.get(*h), Duration::from_secs(1)))
            .map(str::to_owned)
            .collect();
        let gone: Vec<String> = s
            .owner
            .iter()
            .filter(|(h, c)| **c == conn && !hosts.contains(h))
            .map(|(h, _)| h.clone())
            .collect();
        for h in gone {
            s.drop_tab(&h);
        }
        for h in &hosts {
            s.owner.insert(h.clone(), conn);
            if s.tab(h).is_none() {
                s.set_tab(h, Object::new());
            }
        }
        let version = text(m, "version");
        let protocol = number(m, "protocol") as u64;
        // Extension bản cũ không biết gửi mã, nên không trang nào của nó được nhận: phải nói là nó cũ, đừng im lặng.
        if !hosts.is_empty() || s.extension.is_none() || (s.tabs.is_empty() && protocol != PROTOCOL)
        {
            s.extension = Some(version.to_owned());
            s.protocol = Some(protocol);
            s.no_consent = m.get("consent") == Some(&json!(false));
        }
        // Chỉ khi nạp tay lúc phát triển: mã trên đĩa mới hơn bản đang chạy.
        if let Some(on_disk) = self.extension_on_disk()
            && on_disk != version
            && s.reloads < 4
        {
            s.reloads += 1;
            log::info!("nạp lại tiện ích: {version} -> {on_disk}");
            if let Some(tx) = s.conns.get(&conn) {
                let _ = tx.send(r#"{"type":"reload"}"#.into());
            }
        }
        drop(s);
        self.tabs_changed.notify_waiters();
        if hosts.is_empty() {
            spawn_local(Rc::clone(self).reopen_without_extension());
        }
    }

    fn extension_on_disk(&self) -> Option<String> {
        let manifest = self.config.extension_dir.as_ref()?.join("manifest.json");
        let m: Value = serde_json::from_slice(&std::fs::read(manifest).ok()?).ok()?;
        Some(m.get("version")?.as_str()?.to_owned())
    }

    /// Chữ người dùng gõ dở trong ô nhập của trang chat: lưu lại trước khi trang dọn ô đó.
    fn save_draft(&self, host: &str, draft: &str) {
        let id = {
            let mut s = self.state.borrow_mut();
            s.seq += 1;
            s.seq
        };
        self.history.draft(id, SystemTime::now(), host, draft);
    }

    /// Phím thật từ hệ điều hành vào cửa sổ ẩn, khi trang bỏ qua cú bấm do mã tạo.
    pub(super) async fn press_key(&self, host: &str, key: &str) {
        let slot = (host.to_owned(), key.to_owned());
        {
            let mut s = self.state.borrow_mut();
            if within(s.poked.get(&slot), Duration::from_millis(300)) {
                return;
            }
            s.poked.insert(slot, Instant::now());
        }
        let done = self.pages.press_key(host, key).await;
        if matches!(done, Ok(None)) {
            return; // không phải cửa sổ do ta mở, nên không có gì để gửi phím tới
        }
        log::info!(
            "gửi phím {key} tới {host}: {}",
            if done.is_ok() {
                "được"
            } else {
                "không được"
            }
        );
    }

    pub(super) async fn wait_tab(&self, host: &str, limit: Duration) -> bool {
        let there = || self.state.borrow().tabs.iter().any(|(h, _)| h == host);
        let _ = timeout(limit, async {
            while !there() {
                self.tabs_changed.notified().await;
            }
        })
        .await;
        there()
    }

    /// Có trang nhận được lời nói ngay lúc này.
    pub fn can_dictate(&self) -> bool {
        let some_page = self.state.borrow().some_page_is_ready();
        some_page && self.plan(None).is_ok()
    }

    pub(super) fn plan(&self, site: Option<&str>) -> Result<Vec<String>, Fail> {
        let s = self.state.borrow();
        match s.protocol {
            Some(p) if p < PROTOCOL => {
                return Err(Fail::new(
                    ErrorCode::ExtensionOutdated,
                    "tiện ích Chrome quá cũ so với ứng dụng, hãy cập nhật tiện ích",
                ));
            }
            Some(p) if p > PROTOCOL => {
                return Err(Fail::new(
                    ErrorCode::AppOutdated,
                    "ứng dụng quá cũ so với tiện ích Chrome, hãy cập nhật ứng dụng",
                ));
            }
            _ => {}
        }
        if s.no_consent {
            return Err(Fail::new(
                ErrorCode::ConsentNeeded,
                "tiện ích Chrome chưa được bật: mở trang giới thiệu của tiện ích Voice bridge và bấm đồng ý",
            ));
        }
        if s.tabs.is_empty() && !within(s.lost.as_ref(), Duration::from_secs(10)) {
            return Err(Fail::new(
                ErrorCode::ExtensionNotConnected,
                "tiện ích chưa kết nối (đã nạp ở chrome://extensions và chạy `open` chưa?)",
            ));
        }
        if let Some(site) = site {
            let host = host_of(site);
            let known = s.tabs.iter().any(|(h, _)| h == host);
            let coming = within(s.reloading.get(host), Duration::from_secs(15));
            if !s.tabs.is_empty() && !known && !coming {
                let open: Vec<&str> = s.tabs.iter().map(|(h, _)| h.as_str()).collect();
                return Err(Fail::new(
                    ErrorCode::NoChatPage,
                    format!("chưa mở tab {host}; đang có: {}", open.join(", ")),
                ));
            }
            return Ok(vec![host.into(); 2]);
        }
        if s.tabs.is_empty() {
            return Ok(vec![host_of("claude").into(); 2]); // vừa mất kết nối: chờ trang ưu tiên quay lại
        }
        // Trang bị chặn micro chắc chắn hỏng: chỉ thử khi không còn trang nào khác, để báo đúng lý do.
        let all_blocked = s.tabs.iter().all(|(_, tab)| microphone_blocked(tab));
        Ok(plan(
            s.tabs
                .iter()
                .filter(|(_, tab)| all_blocked || !microphone_blocked(tab))
                .map(|(host, tab)| Candidate {
                    host,
                    usable: tab.get("ready") != Some(&json!(false))
                        && (tab.is_empty() || !text(tab, "start").is_empty()),
                    failed_recently: within(s.failed.get(host), COOLDOWN),
                })
                .collect(),
            &s.chosen_hosts(),
        ))
    }

    pub(super) fn first_host(&self, site: Option<&str>) -> Result<String, Fail> {
        let hosts = self.plan(site)?;
        hosts
            .into_iter()
            .next()
            .ok_or_else(|| Fail::new(ErrorCode::NoChatPage, "chưa mở trang nào"))
    }
}
