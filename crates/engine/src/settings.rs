//! Cài đặt của người dùng: một tệp JSON, sửa tay được. Tệp hỏng không bao giờ làm ứng dụng không chạy, và không bao giờ bị xóa.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use voice_bridge_core::shortcut::Shortcut;

/// Tăng khi đổi nghĩa của một khóa đã có. Thêm khóa mới thì không cần.
const VERSION: u32 = 1;
const DEFAULT_TALK_KEY: &str = "F9";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    version: u32,
    pub language: Language,
    /// Phím nói, ví dụ `F9` hoặc `Ctrl+Alt+Space`.
    pub talk_key: String,
    pub keep_history: KeepHistory,
    /// Khóa của bản mới hơn, hoặc người dùng tự thêm. Giữ nguyên khi ghi lại, để lùi về bản cũ không mất gì.
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: VERSION,
            language: Language::System,
            talk_key: DEFAULT_TALK_KEY.to_owned(),
            keep_history: KeepHistory::default(),
            unknown: Map::new(),
        }
    }
}

impl Settings {
    /// Phím ghi sai thì dùng phím mặc định, để người dùng vẫn nói được.
    pub fn shortcut(&self) -> Option<Shortcut> {
        self.talk_key
            .parse()
            .or_else(|e| {
                log::warn!("phím nói trong cài đặt không dùng được ({e}), dùng {DEFAULT_TALK_KEY}");
                DEFAULT_TALK_KEY.parse()
            })
            .ok()
    }
}

/// Giữ chữ đã nói trên máy bao lâu. Âm thanh chỉ giữ một ngày, trừ khi chọn không lưu gì.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KeepHistory {
    /// Không ghi gì ra đĩa, kể cả tạm, nên cũng không khôi phục được câu đang nói dở.
    Nothing,
    OneDay,
    #[default]
    FourteenDays,
    Forever,
}

impl KeepHistory {
    /// `None`: không bao giờ hết hạn.
    pub fn limit(self) -> Option<Duration> {
        const DAY: Duration = Duration::from_secs(24 * 3600);
        match self {
            Self::Nothing => Some(Duration::ZERO),
            Self::OneDay => Some(DAY),
            Self::FourteenDays => Some(DAY * 14),
            Self::Forever => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    /// Theo hệ điều hành; không phải tiếng Việt thì dùng tiếng Anh.
    #[default]
    System,
    Vi,
    En,
}

/// Ngôn ngữ thật sự hiện ra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum InterfaceLanguage {
    Vi,
    En,
}

impl Language {
    /// `system`: ngôn ngữ của hệ điều hành, dạng `vi-VN`.
    pub fn resolve(self, system: Option<&str>) -> InterfaceLanguage {
        let vietnamese = || {
            let main = system.and_then(|tag| tag.split(['-', '_']).next());
            main.is_some_and(|main| main.eq_ignore_ascii_case("vi"))
        };
        match self {
            Self::Vi => InterfaceLanguage::Vi,
            Self::System if vietnamese() => InterfaceLanguage::Vi,
            Self::En | Self::System => InterfaceLanguage::En,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Loaded {
    pub settings: Settings,
    /// Tệp cũ không đọc được, đã đổi sang tên này để người dùng còn xem lại.
    pub broken_copy: Option<PathBuf>,
}

/// Chưa có tệp thì dùng mặc định. Tệp hỏng thì giữ lại dưới tên khác rồi dùng mặc định.
pub fn load(path: &Path) -> io::Result<Loaded> {
    let default = |broken_copy| Loaded {
        settings: Settings::default(),
        broken_copy,
    };
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(default(None)),
        Err(e) => return Err(e),
    };
    if let Ok(settings) = serde_json::from_slice(&bytes) {
        return Ok(Loaded {
            settings,
            broken_copy: None,
        });
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let seconds = now.map_or(0, |d| d.as_secs());
    let copy = path.with_extension(format!("broken-{seconds}.json"));
    std::fs::rename(path, &copy)?;
    Ok(default(Some(copy)))
}

/// Ghi ra tệp tạm rồi đổi tên: mất điện giữa chừng thì còn nguyên bản cũ.
pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?; // chỉ chủ tài khoản đọc được
    serde_json::to_writer_pretty(&mut file, settings)?;
    file.write_all(b"\n")?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, text).unwrap();
        (dir, path)
    }

    #[test]
    fn the_system_language_is_used_only_when_asked() {
        use InterfaceLanguage::{En, Vi};
        for (setting, system, shown) in [
            (Language::System, Some("vi-VN"), Vi),
            (Language::System, Some("vi"), Vi),
            (Language::System, Some("vie"), En),
            (Language::System, Some("fr-FR"), En),
            (Language::System, None, En),
            (Language::En, Some("vi-VN"), En),
            (Language::Vi, Some("en-US"), Vi),
        ] {
            assert_eq!(setting.resolve(system), shown, "{setting:?} {system:?}");
        }
    }

    #[test]
    fn what_is_saved_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("not/yet/there/settings.json");
        assert_eq!(load(&path).unwrap().settings, Settings::default());
        let changed = Settings {
            language: Language::Vi,
            ..Settings::default()
        };
        save(&path, &changed).unwrap();
        save(&path, &changed).unwrap(); // ghi đè tệp đang có, cả trên Windows
        assert_eq!(load(&path).unwrap().settings, changed);
    }

    #[test]
    fn a_talk_key_that_makes_no_sense_falls_back_to_the_usual_one() {
        for (written, used) in [
            ("ctrl+alt+space", "Ctrl+Alt+Space"),
            ("a", "F9"),
            ("", "F9"),
        ] {
            let settings = Settings {
                talk_key: written.into(),
                ..Settings::default()
            };
            assert_eq!(settings.shortcut().unwrap().to_string(), used);
        }
    }

    #[test]
    fn a_broken_file_is_kept_aside_and_defaults_are_used() {
        for text in [
            "",
            "{",
            "[]",
            r#"{"language":"klingon"}"#,
            r#"{"version":"một"}"#,
        ] {
            let (_dir, path) = file(text);
            let loaded = load(&path).unwrap();
            assert_eq!(loaded.settings, Settings::default(), "{text}");
            let copy = loaded.broken_copy.unwrap();
            assert_eq!(std::fs::read_to_string(copy).unwrap(), text);
            assert!(!path.exists());
        }
    }

    #[test]
    fn keys_from_a_newer_version_survive_a_save_by_this_one() {
        let (_dir, path) = file(r#"{"version":9,"language":"en","history":{"days":14}}"#);
        let mut settings = load(&path).unwrap().settings;
        assert_eq!(settings.language, Language::En);
        settings.language = Language::Vi;
        save(&path, &settings).unwrap();
        let written: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(written["history"]["days"], 14);
        assert_eq!(written["version"], 9);
        assert_eq!(written["language"], "vi");
    }
}
