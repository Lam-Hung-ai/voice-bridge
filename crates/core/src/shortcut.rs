//! Tổ hợp phím ghi trong cài đặt, ví dụ `F9` hay `Ctrl+Alt+Space`. Chỉ nhận những tên phím có trong bảng, vì chuỗi này đi tiếp
//! vào lệnh của hệ điều hành.

use std::fmt;
use std::str::FromStr;

/// Phím đứng một mình được: bấm nhầm cũng không gõ ra chữ nào.
const ALONE: [&str; 27] = [
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "F10",
    "F11",
    "F12",
    "F13",
    "F14",
    "F15",
    "F16",
    "F17",
    "F18",
    "F19",
    "F20",
    "F21",
    "F22",
    "F23",
    "F24",
    "Insert",
    "Pause",
    "ScrollLock",
];
/// Phím phải đi kèm `Ctrl`, `Alt` hoặc `Super`, nếu không thì không gõ chữ được nữa.
const WITH_MODIFIER: [&str; 13] = [
    "Space",
    "Tab",
    "Enter",
    "Backspace",
    "Delete",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "Up",
    "Down",
    "Left",
    "Right",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// Phím Windows, hoặc `Cmd` trên macOS.
    pub meta: bool,
    key: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidShortcut {
    UnknownKey(String),
    /// Thiếu phím chính, hoặc có hai phím chính.
    OneKeyNeeded,
    /// Phím gõ ra chữ thì phải đi kèm phím bổ trợ.
    ModifierNeeded(String),
}

impl fmt::Display for InvalidShortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownKey(key) => write!(f, "không biết phím {key:?}"),
            Self::OneKeyNeeded => write!(f, "cần đúng một phím chính"),
            Self::ModifierNeeded(key) => write!(f, "phím {key} phải đi kèm Ctrl, Alt hoặc Super"),
        }
    }
}

impl std::error::Error for InvalidShortcut {}

impl Shortcut {
    /// Phím chính, viết đúng như trong bảng: `F9`, `Space`, `K`.
    pub fn key(&self) -> &str {
        &self.key
    }
}

fn known(part: &str) -> Option<String> {
    let one = part.len() == 1 && part.bytes().all(|b| b.is_ascii_alphanumeric());
    if one {
        return Some(part.to_ascii_uppercase());
    }
    let mut names = ALONE.iter().chain(&WITH_MODIFIER);
    let name = names.find(|n| n.eq_ignore_ascii_case(part))?;
    Some((*name).to_owned())
}

impl FromStr for Shortcut {
    type Err = InvalidShortcut;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut s = Self {
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            key: String::new(),
        };
        for part in text.split('+').map(str::trim) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => s.ctrl = true,
                "alt" | "option" => s.alt = true,
                "shift" => s.shift = true,
                "super" | "meta" | "cmd" | "win" => s.meta = true,
                _ if !s.key.is_empty() => return Err(InvalidShortcut::OneKeyNeeded),
                _ => s.key = known(part).ok_or(InvalidShortcut::UnknownKey(part.to_owned()))?,
            }
        }
        if s.key.is_empty() {
            return Err(InvalidShortcut::OneKeyNeeded);
        }
        if !(s.ctrl || s.alt || s.meta || ALONE.contains(&s.key())) {
            return Err(InvalidShortcut::ModifierNeeded(s.key));
        }
        Ok(s)
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (on, name) in [
            (self.meta, "Super"),
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
        ] {
            if on {
                write!(f, "{name}+")?;
            }
        }
        write!(f, "{}", self.key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_written_one_way_however_it_was_typed() {
        for (typed, written) in [
            ("F9", "F9"),
            ("f9", "F9"),
            ("control + alt+space", "Ctrl+Alt+Space"),
            ("Shift+cmd+k", "Super+Shift+K"),
            ("win+7", "Super+7"),
            ("shift+F10", "Shift+F10"),
        ] {
            let shortcut: Shortcut = typed.parse().unwrap();
            assert_eq!(shortcut.to_string(), written);
            assert_eq!(written.parse(), Ok(shortcut));
        }
    }

    #[test]
    fn anything_else_is_refused() {
        use InvalidShortcut::{ModifierNeeded, OneKeyNeeded, UnknownKey};
        let refused = |text: &str| text.parse::<Shortcut>().unwrap_err();
        for text in ["", "F25", "é", "Ctrl+", r#"F9", os.execute("x"#] {
            assert!(matches!(refused(text), UnknownKey(_)), "{text}");
        }
        for text in ["Ctrl", "F9+F10"] {
            assert_eq!(refused(text), OneKeyNeeded, "{text}");
        }
        for text in ["k", "Space", "Shift+A"] {
            assert!(matches!(refused(text), ModifierNeeded(_)), "{text}");
        }
    }
}
