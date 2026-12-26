//! Nơi duy nhất đọc biến môi trường.

use std::env;
use std::path::PathBuf;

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
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            endpoint: endpoint(),
            port: var("WEBSTT_PORT")
                .and_then(|v| v.parse().ok())
                .unwrap_or(8766),
            origin: format!("chrome-extension://{EXTENSION_ID}"),
            stats: stats_file(),
            extension_dir: var("WEBSTT_EXT").map(PathBuf::from),
            tail_frames: var("WEBSTT_TAIL").and_then(|v| v.parse().ok()).unwrap_or(2),
            trail_ms: var("WEBSTT_TRAIL").and_then(|v| v.parse().ok()),
        }
    }

    pub fn windows_file(&self) -> PathBuf {
        beside(&self.endpoint, ".windows")
    }
}

/// `a/b.sock` + `.lock` -> `a/b.sock.lock`
pub fn beside(path: &std::path::Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

/// Nơi dòng lệnh và giao diện gặp engine: tệp socket, hoặc named pipe trên Windows.
pub fn endpoint() -> PathBuf {
    endpoint_from(var("WEBSTT_SOCK"), var("XDG_RUNTIME_DIR"))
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
        .join("webstt.sock")
}

/// Thư mục chỉ người dùng này ghi được, giống `webstt.py`. Không lùi về `/tmp`: ở đó người dùng khác dựng sẵn được socket giả.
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

pub fn stats_file() -> PathBuf {
    if let Some(p) = var("WEBSTT_STATS") {
        return p.into();
    }
    let home = env::home_dir().unwrap_or_else(env::temp_dir);
    let state = if cfg!(windows) {
        var("LOCALAPPDATA").map_or(home, PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else {
        home.join(".local/state")
    };
    state.join("webstt/turns.jsonl")
}

/// Trình duyệt và profile để mở trang chat. `None` là để từng hệ điều hành tự chọn.
pub fn browser() -> (Option<String>, String) {
    (
        var("WEBSTT_BROWSER"),
        var("WEBSTT_PROFILE").unwrap_or_else(|| "Default".into()),
    )
}

pub fn keep_visible() -> bool {
    var("WEBSTT_VISIBLE").is_some()
}

pub fn suffix() -> String {
    env::var("WEBSTT_SUFFIX").unwrap_or_else(|_| " ".into())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::os::unix::fs::MetadataExt;

    /// Dòng lệnh, engine và ứng dụng desktop cùng gọi `endpoint`, nên cùng tới một nơi.
    #[test]
    fn socket_never_falls_back_to_a_shared_directory() {
        let me = std::fs::metadata("/proc/self").unwrap().uid();
        let own = format!("/run/user/{me}/webstt.sock");
        let some = |s: &str| Some(s.to_owned());
        assert_eq!(endpoint_from(None, None), PathBuf::from(own));
        assert_eq!(
            endpoint_from(None, some("/run/x")),
            PathBuf::from("/run/x/webstt.sock")
        );
        assert_eq!(endpoint_from(some("/a/s"), None), PathBuf::from("/a/s"));
        assert_eq!(Config::from_env().endpoint, endpoint());
    }
}
