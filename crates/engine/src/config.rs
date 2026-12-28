//! Nơi duy nhất đọc biến môi trường.

use crate::browsers::{self, DEFAULT_PROFILE, Launch};
use crate::chat_pages::{self, Page};
use crate::history;
use crate::settings::{self, KeepHistory, Settings};
use serde_json::{Value, json};
use std::env;
use std::path::{Path, PathBuf};
use voice_bridge_core::shortcut::Shortcut;
use voice_bridge_core::words::WORDS;

/// ID của extension; chỉ nhận kết nối từ đúng nó, vì trang web bất kỳ cũng thử nối tới 127.0.0.1 được.
const EXTENSION_ID: &str = "amhcioodpgpempepjkchdoaodfhaedjg";

fn var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.is_empty())
}

#[derive(Debug, Clone)]
pub struct Config {
    pub endpoint: PathBuf,
    pub port: u16,
    pub origin: String,
    pub stats: PathBuf,
    /// Thư mục extension khi nạp tay lúc phát triển: mã trên đĩa mới hơn thì bảo extension tự nạp lại.
    pub extension_dir: Option<PathBuf>,
    pub tail_frames: usize,
    pub trail_ms: Option<usize>,
    /// Nơi đọc lại cài đặt khi giao diện báo là đã đổi.
    pub settings_file: PathBuf,
    /// Phím nói lúc mới chạy. `None`: chỉ nghe lệnh, ví dụ trong bài thử.
    pub talk_key: Option<Shortcut>,
    /// ID của micro người dùng chọn. `None`: micro mặc định của hệ thống.
    pub microphone: Option<String>,
    /// Các trang engine tự mở và tự mở lại, nguồn chính đứng đầu. Trống: ai mở trang nào thì dùng trang đó.
    pub pages: Vec<Page>,
    /// `None`: engine này không giữ lịch sử và không đụng tới lịch sử có sẵn, ví dụ trong bài thử.
    pub keep_history: Option<KeepHistory>,
    /// Chưa qua màn hình đầu thì không mở micro. Chỉ ứng dụng desktop có màn hình đó; `vbctl serve` thì không hỏi.
    pub asks_first: bool,
    /// Người dùng đã qua màn hình đầu.
    pub set_up: bool,
    /// Từ khóa nhận nút gửi thêm cho extension, xem `voice_bridge_core::words`.
    pub words: Value,
    /// Báo bằng thông báo của hệ thống, khi không có khung nổi.
    pub notify: bool,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            endpoint: endpoint(),
            port: var("VOICE_BRIDGE_PORT")
                .and_then(|v| v.parse().ok())
                .unwrap_or(8766),
            origin: format!("chrome-extension://{EXTENSION_ID}"),
            stats: stats_file(),
            extension_dir: var("VOICE_BRIDGE_EXT").map(PathBuf::from),
            tail_frames: var("VOICE_BRIDGE_TAIL")
                .and_then(|v| v.parse().ok())
                .unwrap_or(2),
            trail_ms: var("VOICE_BRIDGE_TRAIL").and_then(|v| v.parse().ok()),
            settings_file: settings_file(),
            talk_key: None,
            microphone: None,
            pages: Vec::new(),
            keep_history: None,
            asks_first: false,
            set_up: false,
            words: words(),
            notify: false,
        }
    }

    /// Nghe phím nói, mở trang chat và giữ lịch sử như người dùng chọn.
    pub fn with_settings(mut self, settings: &Settings) -> Self {
        self.pages = pages(settings);
        self.microphone = settings.microphone.as_ref().map(|m| m.id.clone());
        self.set_up = settings.is_set_up();
        self.keep_history = Some(settings.keep_history);
        self.talk_key = talk_key(settings);
        self
    }

    /// Như lúc mới chạy, nhưng theo cài đặt của lúc này. Không đọc được thì giữ cài đặt đang có.
    pub fn up_to_date(&self) -> Self {
        let follows_settings = self.keep_history.is_some();
        match settings::load(&self.settings_file) {
            Ok(loaded) if follows_settings => self.clone().with_settings(&loaded.settings),
            _ => self.clone(),
        }
    }

    pub fn history_dir(&self) -> PathBuf {
        history::beside_stats(&self.stats)
    }

    /// Đã nhắc "giữ phím để nói" mấy lần, để nhắc đủ rồi thì thôi hẳn. Xóa tệp này là nhắc lại từ đầu.
    pub fn hints_file(&self) -> PathBuf {
        self.stats.with_file_name("hints-shown")
    }

    /// Các cửa sổ chat đang mở và mã ghép cặp của chúng. Trên Windows `endpoint` là named pipe, không đặt tệp cạnh nó được.
    pub fn pages_file(&self) -> PathBuf {
        if cfg!(windows) {
            self.stats.with_file_name("chat-pages.json")
        } else {
            beside(&self.endpoint, ".pages")
        }
    }

    /// Trước 27/12/2026 dữ liệu nằm ở thư mục `webstt`. Chuyển sang chỗ mới một lần; chỗ mới đã có tệp thì không đụng tới.
    /// Bản Python dự phòng vẫn ghi vào thư mục cũ, nên không xóa thư mục đó.
    ///
    /// Chỉ chuyển khi engine này dùng đúng chỗ mặc định: bài thử tự chọn chỗ khác, không được đụng dữ liệu thật.
    pub fn move_old_data(&self) -> std::io::Result<()> {
        let new = state_dir();
        if self.stats != new.join(STATS) {
            return Ok(());
        }
        let old = if cfg!(any(windows, target_os = "macos")) {
            state_base()
        } else {
            home().join(".local/state") // bản cũ không xét XDG_STATE_HOME
        };
        move_files(&old.join("webstt"), &new)
    }
}

/// `VOICE_BRIDGE_TALK_KEY` thay cho phím trong cài đặt; đặt rỗng là không nghe phím nào.
pub fn talk_key(settings: &Settings) -> Option<Shortcut> {
    match env::var("VOICE_BRIDGE_TALK_KEY") {
        Err(_) => settings.shortcut(),
        Ok(chosen) => chosen.parse().ok(),
    }
}

/// `VOICE_BRIDGE_SITES` thay cho nguồn trong cài đặt; đặt rỗng là không tự mở trang nào.
pub fn pages(settings: &Settings) -> Vec<Page> {
    if let Ok(chosen) = env::var("VOICE_BRIDGE_SITES") {
        return chat_pages::pages_named(&chosen);
    }
    match &settings.sources {
        Some(sources) if !sources.is_empty() => {
            chat_pages::pages_chosen(sources, &browsers::installed())
        }
        _ => Vec::new(),
    }
}

/// `VOICE_BRIDGE_WORDS`: JSON thay cho danh sách sẵn có, để thử nhãn mới trên trang thật mà không phải dựng lại.
fn words() -> Value {
    let chosen = var("VOICE_BRIDGE_WORDS").and_then(|json| serde_json::from_str(&json).ok());
    chosen.unwrap_or_else(|| WORDS.into_iter().map(|(k, w)| (k, json!(w))).collect())
}

/// `a/b.sock` + `.lock` -> `a/b.sock.lock`
pub fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

/// Nơi dòng lệnh và giao diện gặp engine: tệp socket, hoặc named pipe trên Windows.
pub fn endpoint() -> PathBuf {
    endpoint_from(var("VOICE_BRIDGE_SOCK"), var("XDG_RUNTIME_DIR"))
}

fn endpoint_from(chosen: Option<String>, runtime_dir: Option<String>) -> PathBuf {
    if let Some(p) = chosen {
        return p.into();
    }
    if cfg!(windows) {
        return r"\\.\pipe\voice-bridge".into();
    }
    runtime_dir
        .map_or_else(private_dir, PathBuf::from)
        .join("voice-bridge.sock")
}

/// Thư mục chỉ người dùng này ghi được, giống `voice_bridge.py`. Không lùi về `/tmp`: ở đó người dùng khác dựng sẵn được socket giả.
#[cfg(target_os = "linux")]
fn private_dir() -> PathBuf {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").map_or_else(
        |_| env::temp_dir(),
        |me| PathBuf::from(format!("/run/user/{}", me.uid())),
    )
}

/// Trên macOS thư mục tạm vốn là của riêng từng người dùng.
#[cfg(not(target_os = "linux"))]
fn private_dir() -> PathBuf {
    env::temp_dir()
}

/// Số đo và bản sao lưu ô nhập.
pub fn stats_file() -> PathBuf {
    var("VOICE_BRIDGE_STATS").map_or_else(|| state_dir().join(STATS), PathBuf::from)
}

/// Nhật ký của ứng dụng desktop. `vbctl` thì in thẳng ra màn hình.
pub fn log_dir() -> PathBuf {
    var("VOICE_BRIDGE_LOGS").map_or_else(|| state_dir().join("logs"), PathBuf::from)
}

/// Bản mới nhất đã thấy. Giờ sửa tệp là lần hỏi gần nhất.
pub fn newest_version_file() -> PathBuf {
    Config::from_env().stats.with_file_name("newest-version")
}

pub fn settings_file() -> PathBuf {
    if let Some(p) = var("VOICE_BRIDGE_SETTINGS") {
        return p.into();
    }
    let dir = if cfg!(any(windows, target_os = "macos")) {
        app_data(var("APPDATA"))
    } else {
        xdg("XDG_CONFIG_HOME", ".config")
    };
    dir.join(APP_DIR).join("settings.json")
}

const APP_DIR: &str = "voice-bridge";
const STATS: &str = "turns.jsonl";
pub const DRAFTS: &str = "drafts.txt";

fn home() -> PathBuf {
    env::home_dir().unwrap_or_else(env::temp_dir)
}

/// `XDG_*` chỉ có nghĩa khi là đường dẫn tuyệt đối, theo đúng quy ước của XDG.
fn xdg(name: &str, fallback: &str) -> PathBuf {
    let chosen = var(name).map(PathBuf::from).filter(|p| p.is_absolute());
    chosen.unwrap_or_else(|| home().join(fallback))
}

fn app_data(windows: Option<String>) -> PathBuf {
    if cfg!(windows) {
        windows.map_or_else(home, PathBuf::from)
    } else {
        home().join("Library/Application Support")
    }
}

fn state_base() -> PathBuf {
    if cfg!(any(windows, target_os = "macos")) {
        app_data(var("LOCALAPPDATA"))
    } else {
        xdg("XDG_STATE_HOME", ".local/state")
    }
}

fn state_dir() -> PathBuf {
    state_base().join(APP_DIR)
}

fn move_files(from: &Path, to: &Path) -> std::io::Result<()> {
    for (old, new) in [(STATS, STATS), ("o-nhap-cu.txt", DRAFTS)] {
        let (old, new) = (from.join(old), to.join(new));
        if old.exists() && !new.exists() {
            std::fs::create_dir_all(to)?;
            std::fs::rename(old, new)?;
        }
    }
    Ok(())
}

/// Trình duyệt và profile cho dòng lệnh: biến môi trường, không có thì trình duyệt đầu tiên tìm thấy.
pub fn browser() -> (Launch, String) {
    let found = || browsers::installed().first().map(Launch::from);
    let usual = || Launch::parse("google-chrome-stable");
    let chosen = var("VOICE_BRIDGE_BROWSER").map(|command| Launch::parse(&command));
    (
        chosen.or_else(found).unwrap_or_else(usual),
        var("VOICE_BRIDGE_PROFILE").unwrap_or_else(|| DEFAULT_PROFILE.into()),
    )
}

pub fn keep_visible() -> bool {
    var("VOICE_BRIDGE_VISIBLE").is_some()
}

pub fn suffix() -> String {
    env::var("VOICE_BRIDGE_SUFFIX").unwrap_or_else(|_| " ".into())
}

#[cfg(test)]
mod data_tests {
    use super::*;

    #[test]
    fn old_data_moves_once_and_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let (old, new) = (dir.path().join("webstt"), dir.path().join("voice-bridge"));
        move_files(&old, &new).unwrap();
        assert!(!new.exists(), "máy mới: không tạo thư mục thừa");

        std::fs::create_dir(&old).unwrap();
        std::fs::write(old.join(STATS), "cũ").unwrap();
        std::fs::write(old.join("o-nhap-cu.txt"), "nháp").unwrap();
        move_files(&old, &new).unwrap();
        assert_eq!(std::fs::read_to_string(new.join(STATS)).unwrap(), "cũ");
        assert_eq!(std::fs::read_to_string(new.join(DRAFTS)).unwrap(), "nháp");
        assert!(!old.join(STATS).exists());

        // Bản Python chạy lại sau đó, tạo tệp mới ở chỗ cũ.
        std::fs::write(old.join(STATS), "python").unwrap();
        move_files(&old, &new).unwrap();
        assert_eq!(std::fs::read_to_string(new.join(STATS)).unwrap(), "cũ");
        assert!(old.join(STATS).exists(), "không mất phần chưa chuyển");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    /// Dòng lệnh, engine và ứng dụng desktop cùng gọi `endpoint`, nên cùng tới một nơi.
    #[test]
    fn socket_never_falls_back_to_a_shared_directory() {
        let me = std::fs::metadata("/proc/self").unwrap().uid();
        let own = format!("/run/user/{me}/voice-bridge.sock");
        let some = |s: &str| Some(s.to_owned());
        assert_eq!(endpoint_from(None, None), PathBuf::from(own));
        assert_eq!(
            endpoint_from(None, some("/run/x")),
            PathBuf::from("/run/x/voice-bridge.sock")
        );
        assert_eq!(endpoint_from(some("/a/s"), None), PathBuf::from("/a/s"));
        assert_eq!(Config::from_env().endpoint, endpoint());
    }
}
