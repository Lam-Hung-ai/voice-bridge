//! Cài đặt của người dùng: một tệp JSON, sửa tay được. Tệp hỏng không bao giờ làm ứng dụng không chạy, và không bao giờ bị xóa.

use crate::browsers::BrowserId;
use crate::mic::Microphone;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use voice_bridge_core::shortcut::Shortcut;
use voice_bridge_core::sources::Site;

/// Tăng khi đổi nghĩa của một khóa đã có. Thêm khóa mới thì không cần.
const VERSION: u32 = 1;
/// Điều người dùng phải biết trước khi dùng: giọng nói đi đâu, tài khoản có thể gặp gì. Đổi nội dung đó ở màn hình đầu thì tăng số này
/// để hỏi lại.
pub const TERMS: u32 = 1;
const DEFAULT_TALK_KEY: &str = "F9";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    version: u32,
    pub language: Language,
    /// Phím nói, ví dụ `F9` hoặc `Ctrl+Alt+Space`.
    pub talk_key: String,
    /// `None`: micro mặc định của hệ thống.
    pub microphone: Option<Microphone>,
    /// Khung nổi nằm ở đâu. Chỉ ứng dụng desktop dùng.
    pub overlay_position: OverlayPosition,
    pub keep_history: KeepHistory,
    /// Mỗi ngày hỏi GitHub một lần xem có bản mới không. Chỉ ứng dụng desktop dùng.
    pub check_for_updates: bool,
    /// Nguồn nhận dạng, cái đầu là nguồn chính. `None`: người dùng chưa chọn lần nào.
    #[serde(deserialize_with = "sources_we_know")]
    pub sources: Option<Vec<ChatSource>>,
    /// Người dùng đã đồng ý với bản nào của [`TERMS`]. 0: chưa đồng ý lần nào.
    pub agreed_to: u32,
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
            microphone: None,
            overlay_position: OverlayPosition::default(),
            keep_history: KeepHistory::default(),
            check_for_updates: true,
            sources: None,
            agreed_to: 0,
            unknown: Map::new(),
        }
    }
}

impl Settings {
    /// Đã qua màn hình đầu: biết giọng nói đi đâu, và đã chọn nguồn.
    pub fn is_set_up(&self) -> bool {
        self.agreed_to >= TERMS && self.sources.is_some()
    }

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

/// Một nguồn: trang chat nào, trong trình duyệt và tài khoản nào.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatSource {
    #[serde(with = "site_name")]
    pub site: Site,
    pub browser: BrowserId,
    /// Tên thư mục profile, không phải tên người dùng đặt: tên thì đổi được.
    pub profile: String,
}

mod site_name {
    use serde::de::{Deserialize, Deserializer, Error};
    use serde::ser::Serializer;
    use voice_bridge_core::sources::Site;

    pub fn serialize<S: Serializer>(site: &Site, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(site.name())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Site, D::Error> {
        let name = String::deserialize(from)?;
        Site::parse(&name).ok_or_else(|| D::Error::custom(format!("không biết trang {name}")))
    }
}

/// Bản mới hơn có thể thêm trang hay trình duyệt. Lùi về bản này thì bỏ qua nguồn lạ, đừng coi cả tệp là hỏng.
fn sources_we_know<'de, D: Deserializer<'de>>(
    from: D,
) -> Result<Option<Vec<ChatSource>>, D::Error> {
    let written = Option::<Vec<Value>>::deserialize(from)?;
    let known = |list: Vec<Value>| {
        let read = list.into_iter().map(serde_json::from_value);
        read.filter_map(Result::ok).collect()
    };
    Ok(written.map(known))
}

/// Không có lựa chọn tắt hẳn: micro đang mở thì người dùng phải thấy.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OverlayPosition {
    #[default]
    Bottom,
    Top,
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

pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    private_replace(path, |file| {
        serde_json::to_writer_pretty(&mut *file, settings)?;
        file.write_all(b"\n")
    })
}

/// Ghi ra tệp tạm rồi đổi tên: mất điện giữa chừng thì còn nguyên bản cũ. Chỉ chủ tài khoản đọc được.
pub(crate) fn private_replace(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    write(file.as_file_mut())?;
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
    fn sources_are_written_by_name_and_unknown_ones_are_skipped() {
        let (_dir, path) = file(
            r#"{"sources":[
                {"site":"grok","browser":"brave","profile":"Profile 1"},
                {"site":"mistral","browser":"brave","profile":"Default"},
                {"site":"claude","browser":"opera","profile":"Default"},
                {"site":"claude","browser":"chrome","profile":"Default"}]}"#,
        );
        let settings = load(&path).unwrap().settings;
        let source = |site, browser, profile: &str| ChatSource {
            site,
            browser,
            profile: profile.into(),
        };
        let known = vec![
            source(Site::Grok, BrowserId::Brave, "Profile 1"),
            source(Site::Claude, BrowserId::Chrome, "Default"),
        ];
        assert_eq!(settings.sources, Some(known));
        save(&path, &settings).unwrap();
        assert_eq!(load(&path).unwrap().settings, settings);
        assert_eq!(
            Settings::default().sources,
            None,
            "chưa hỏi thì khác với chọn trống"
        );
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
