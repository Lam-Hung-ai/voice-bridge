//! Trang chat và extension: kết nối nào giữ trang nào, trang nào dùng được, chọn trang cho một lượt.

use super::{Engine, flag, number, text, within};
use crate::Object;
use crate::turn::Fail;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::spawn_blocking;
use tokio::time::timeout;
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_core::sources::{COOLDOWN, Candidate, host_of, plan};

/// Phiên bản giao thức với extension. Chỉ tăng khi đổi theo cách làm bản cũ hỏng; phiên bản extension thì đổi tự do.
pub(super) const PROTOCOL: u64 = 1;

/// Trang có ô nhập và nút đọc chính tả.
pub(super) fn usable(tab: &Object) -> bool {
    flag(tab, "ready") && !text(tab, "start").is_empty()
}

impl Engine {
    pub fn connected(&self, tx: UnboundedSender<String>) -> u64 {
        let mut s = self.state.borrow_mut();
        s.seq += 1;
        let id = s.seq;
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

    pub fn ping(&self) {
        for tx in self.state.borrow().conns.values() {
            let _ = tx.send(r#"{"type":"ping"}"#.into());
        }
    }

    /// Trang không còn kết nối thì tin bị bỏ; `disconnected` đã báo lỗi cho lượt đang chạy.
    pub(super) fn send(&self, host: &str, message: &Value) {
        let s = self.state.borrow();
        if let Some(tx) = s.owner.get(host).and_then(|c| s.conns.get(c)) {
            let _ = tx.send(message.to_string());
        }
    }

    pub fn on_message(self: &Rc<Self>, conn: u64, m: Object) {
        let host = text(&m, "host").to_owned();
        let current = self.state.borrow().attempt.clone();
        if matches!(text(&m, "type"), "tabs" | "info" | "gone") {
            self.changed.notify_one();
        }
        match text(&m, "type") {
            "tabs" => self.on_tabs(conn, &m),
            "info" => {
                let mut s = self.state.borrow_mut();
                s.owner.insert(host.clone(), conn);
                let tab = ["ready", "active", "start", "mic", "visible"]
                    .map(|k| (k.to_owned(), m.get(k).cloned().unwrap_or(Value::Null)))
                    .into_iter()
                    .collect();
                s.set_tab(&host, tab);
            }
            "gone" => {
                let mut s = self.state.borrow_mut();
                if s.owner.get(&host) != Some(&conn) {
                    return;
                }
                s.drop_tab(&host);
                if let Some(a) = current.filter(|a| a.host == host) {
                    a.lost("tab đã đóng hoặc tải lại");
                }
            }
            "draft" => self.save_draft(&host, text(&m, "text")),
            "state" => log::info!("{}", text(&m, "state")),
            kind => {
                let Some(a) = current.filter(|a| m.get("id") == Some(&json!(a.id))) else {
                    return;
                };
                let progress = kind == "pos";
                self.on_attempt(&a, m);
                if progress {
                    return; // 50 tin mỗi giây: không đánh thức vòng điều khiển
                }
            }
        }
        if let Some(a) = &self.state.borrow().attempt {
            a.wake.notify_one();
        }
    }

    fn on_tabs(&self, conn: u64, m: &Object) {
        let mut s = self.state.borrow_mut();
        let hosts: Vec<String> = m
            .get("hosts")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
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
            if !s.tabs.iter().any(|(t, _)| t == h) {
                s.tabs.push((h.clone(), Object::new()));
            }
        }
        let version = text(m, "version");
        if !hosts.is_empty() || s.extension.is_none() {
            s.extension = Some(version.to_owned());
            s.protocol = Some(number(m, "protocol") as u64);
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
        let (chat, saved) = (Arc::clone(&self.windows), self.config.windows_file());
        let (h, k) = (host.to_owned(), key.to_owned());
        let done = spawn_blocking(move || {
            let known: HashMap<String, String> =
                serde_json::from_slice(&std::fs::read(saved).ok()?).ok()?;
            Some(chat.press_key(known.get(&h)?, &k))
        })
        .await;
        let Ok(Some(done)) = done else {
            return; // không phải cửa sổ do ta mở, nên không có gì để gửi phím tới
        };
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
        let some_page = self.state.borrow().tabs.iter().any(|(_, tab)| usable(tab));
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
        Ok(plan(
            s.tabs
                .iter()
                .map(|(host, tab)| Candidate {
                    host,
                    usable: tab.get("ready") != Some(&json!(false))
                        && (tab.is_empty() || !text(tab, "start").is_empty()),
                    failed_recently: within(s.failed.get(host), COOLDOWN),
                })
                .collect(),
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
