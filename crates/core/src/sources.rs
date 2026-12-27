//! Chọn trang chat cho một lượt nói.

use std::time::Duration;

/// Trang chat dùng làm nguồn nhận dạng, theo thứ tự ưu tiên đo trên trang thật.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Site {
    Claude,
    Grok,
    ChatGpt,
    Gemini,
}

impl Site {
    pub const ALL: [Self; 4] = [Self::Claude, Self::Grok, Self::ChatGpt, Self::Gemini];

    /// Tên trong cài đặt và trên dòng lệnh.
    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Grok => "grok",
            Self::ChatGpt => "chatgpt",
            Self::Gemini => "gemini",
        }
    }

    pub fn host(self) -> &'static str {
        match self {
            Self::Claude => "claude.ai",
            Self::Grok => "grok.com",
            Self::ChatGpt => "chatgpt.com",
            Self::Gemini => "gemini.google.com",
        }
    }

    /// Địa chỉ mở ra là có sẵn ô nhập trống.
    pub fn url(self) -> &'static str {
        match self {
            Self::Claude => "https://claude.ai/new",
            Self::Grok => "https://grok.com/",
            Self::ChatGpt => "https://chatgpt.com/",
            Self::Gemini => "https://gemini.google.com/app",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
}

/// Trang vừa hỏng thì để sau cùng trong khoảng này.
pub const COOLDOWN: Duration = Duration::from_secs(600);

pub fn host_of(site: &str) -> &str {
    Site::parse(site).map_or(site, |site| site.host())
}

/// Trang cần nghe thêm im lặng sau âm cuối (ms), nếu không máy chủ của nó chốt sớm và bỏ mất câu cuối: docs/04, mục 3.
pub fn trail_ms(host: &str) -> usize {
    if host == "gemini.google.com" { 600 } else { 0 }
}

pub struct Candidate<'a> {
    pub host: &'a str,
    /// Trang có ô nhập và nút đọc chính tả. Chưa biết thì coi là có.
    pub usable: bool,
    pub failed_recently: bool,
}

/// Thứ tự thử. `chosen`: các trang người dùng chọn, cái đầu là nguồn chính; trang khác đang mở thì xếp sau. Chỉ có một trang thì
/// thử nó hai lần.
pub fn plan(mut candidates: Vec<Candidate<'_>>, chosen: &[String]) -> Vec<String> {
    let usual = Site::ALL.map(Site::host);
    let at = |order: &[&str], host: &str| order.iter().position(|h| *h == host);
    let chosen: Vec<&str> = chosen.iter().map(String::as_str).collect();
    let rank = |host: &str| {
        let last = usize::MAX;
        (
            at(&chosen, host).unwrap_or(last),
            at(&usual, host).unwrap_or(last),
        )
    };
    candidates.sort_by_key(|c| (c.failed_recently, !c.usable, rank(c.host)));
    let mut hosts: Vec<String> = candidates.iter().map(|c| c.host.to_owned()).collect();
    if let [only] = hosts.as_slice() {
        hosts.push(only.clone());
    }
    hosts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(host: &str, usable: bool, failed_recently: bool) -> Candidate<'_> {
        Candidate {
            host,
            usable,
            failed_recently,
        }
    }

    #[test]
    fn best_working_source_goes_first() {
        let all = vec![
            c("gemini.google.com", true, false),
            c("chatgpt.com", true, false),
            c("grok.com", false, false),
            c("claude.ai", true, true),
        ];
        assert_eq!(
            plan(all, &[]),
            ["chatgpt.com", "gemini.google.com", "grok.com", "claude.ai"]
        );
    }

    #[test]
    fn the_order_the_user_chose_comes_first() {
        let all = || {
            ["claude.ai", "x.localhost", "gemini.google.com", "grok.com"].map(|h| c(h, true, false))
        };
        let chosen = ["gemini.google.com", "grok.com"].map(str::to_owned);
        assert_eq!(
            plan(all().into(), &chosen),
            ["gemini.google.com", "grok.com", "claude.ai", "x.localhost"]
        );
        let broken = vec![
            c("gemini.google.com", true, true),
            c("grok.com", true, false),
        ];
        assert_eq!(plan(broken, &chosen), ["grok.com", "gemini.google.com"]);
    }

    #[test]
    fn every_site_is_known_by_its_name() {
        for site in Site::ALL {
            assert_eq!(Site::parse(site.name()), Some(site));
            assert!(site.url().starts_with(&format!("https://{}/", site.host())));
        }
        assert_eq!(host_of("grok"), "grok.com");
        assert_eq!(host_of("x.localhost"), "x.localhost");
    }

    #[test]
    fn a_single_source_is_tried_twice() {
        assert_eq!(
            plan(vec![c("claude.ai", true, false)], &[]),
            ["claude.ai", "claude.ai"]
        );
        assert!(plan(vec![], &[]).is_empty());
    }
}
