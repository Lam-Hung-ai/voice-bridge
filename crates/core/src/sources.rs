//! Chọn trang chat cho một lượt nói.

use std::time::Duration;

/// Tên ngắn và tên miền, theo thứ tự ưu tiên đo trên trang thật.
pub const SITES: [(&str, &str); 4] = [
    ("claude", "claude.ai"),
    ("grok", "grok.com"),
    ("chatgpt", "chatgpt.com"),
    ("gemini", "gemini.google.com"),
];

/// Trang vừa hỏng thì để sau cùng trong khoảng này.
pub const COOLDOWN: Duration = Duration::from_secs(600);

pub fn host_of(site: &str) -> &str {
    SITES
        .iter()
        .find(|(name, _)| *name == site)
        .map_or(site, |(_, host)| host)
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

/// Thứ tự thử. Chỉ có một trang thì thử nó hai lần.
pub fn plan(mut candidates: Vec<Candidate<'_>>) -> Vec<String> {
    let rank = |host: &str| SITES.iter().position(|(_, h)| *h == host).unwrap_or(99);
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
            plan(all),
            ["chatgpt.com", "gemini.google.com", "grok.com", "claude.ai"]
        );
    }

    #[test]
    fn a_single_source_is_tried_twice() {
        assert_eq!(
            plan(vec![c("claude.ai", true, false)]),
            ["claude.ai", "claude.ai"]
        );
        assert!(plan(vec![]).is_empty());
    }
}
