//! Xử lý chữ trang trả về, trước khi chèn vào ứng dụng của người dùng.

use crate::audio::{FRAME_MS, Recording};

/// Bỏ ký tự điều khiển, đổi xuống dòng thành dấu cách: chữ có thể được dán vào terminal, nơi một dấu xuống dòng là chạy lệnh.
pub fn single_line(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let c = if c.is_whitespace() { ' ' } else { c };
        let invisible = c.is_control()
            || matches!(c, '\u{200b}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
        if !invisible && !(c == ' ' && out.ends_with(' ')) {
            out.push(c);
        }
    }
    out.trim().to_owned()
}

/// Trang nào cũng tự thêm dấu chấm ở cuối lượt nói, người dùng không muốn. Giữ "?", "!", "..." và chữ viết tắt như "v.v.".
pub fn drop_final_stop(s: &str) -> &str {
    if s.ends_with("..") || ends_with_abbreviation(s) || s.chars().count() == 1 {
        return s;
    }
    s.strip_suffix(['.', '。']).unwrap_or(s)
}

/// Kết thúc bằng ít nhất hai cặp "chữ cái + dấu chấm" đứng riêng thành một từ.
fn ends_with_abbreviation(s: &str) -> bool {
    let mut rest = s;
    for pairs in 1.. {
        let Some(r) = rest
            .strip_suffix('.')
            .and_then(|r| r.strip_suffix(char::is_alphabetic))
        else {
            return false;
        };
        rest = r;
        let word_before = rest
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        if pairs >= 2 && !word_before {
            return true;
        }
    }
    false
}

/// Chữ ít bất thường so với thời gian có tiếng. Đo thật: lượt bị cụt 2,5 đến 6 ký tự/giây, lượt đủ từ 14 trở lên.
pub fn looks_cut(text: &str, rec: &Recording) -> bool {
    let chars: f64 = text
        .chars()
        .map(|c| {
            if ('\u{2e80}'..='\u{ffef}').contains(&c) {
                2.5
            } else {
                1.0
            }
        })
        .sum();
    let secs = (rec.loud_frames() * FRAME_MS) as f64 / 1000.0;
    secs >= 2.5 && chars / secs < 8.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_stop_is_dropped_but_meaning_is_kept() {
        for (given, wanted) in [
            ("Xin chào.", "Xin chào"),
            ("Xin chào. Tạm biệt.", "Xin chào. Tạm biệt"),
            ("你好。", "你好"),
            ("Bạn khỏe không?", "Bạn khỏe không?"),
            ("Tuyệt!", "Tuyệt!"),
            ("Để xem...", "Để xem..."),
            ("táo, cam, v.v.", "táo, cam, v.v."),
            ("sống ở U.S.A.", "sống ở U.S.A."),
            ("bản 1.2.", "bản 1.2"),
            ("lớp A.", "lớp A"),
            (".", "."),
            ("", ""),
        ] {
            assert_eq!(drop_final_stop(given), wanted);
        }
    }

    #[test]
    fn pasted_text_can_never_press_enter() {
        assert_eq!(
            single_line("rm -rf x\r\nxong\n\n nhé\t!"),
            "rm -rf x xong nhé !"
        );
        assert_eq!(single_line("a\u{1b}[31mb\u{202e}c\u{0}"), "a[31mbc");
        assert_eq!(single_line("  tiếng\u{a0}Việt  "), "tiếng Việt");
    }
}
