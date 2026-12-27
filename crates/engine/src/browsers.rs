//! Trình duyệt nhân Chromium và các profile đang có trên máy, để người dùng chọn nơi họ đã đăng nhập.
//!
//! Chỉ đọc **tên** profile trong tệp `Local State`. Không đọc mật khẩu, cookie hay lịch sử.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::env;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BrowserId {
    Chrome,
    Chromium,
    Brave,
    Edge,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Browser {
    pub id: BrowserId,
    #[serde(skip)] // giao diện không cần biết nó nằm ở đâu
    pub program: PathBuf,
    /// Theo thứ tự trình duyệt tự xếp. Không bao giờ trống.
    pub profiles: Vec<Profile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    /// Tên thư mục, dùng cho `--profile-directory`.
    pub directory: String,
    /// Tên người dùng đặt. Trống là trình duyệt chưa chạy lần nào.
    pub name: String,
}

/// Chạy trình duyệt thế nào. Tách sẵn thành từng phần, vì đường dẫn trên Windows và macOS có dấu cách.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: PathBuf,
    pub args: Vec<String>,
}

impl Launch {
    /// `chromium --user-data-dir=/x`: các phần cách nhau bằng dấu cách.
    pub fn parse(command: &str) -> Self {
        let mut parts = command.split_whitespace().map(str::to_owned);
        Self {
            program: parts.next().unwrap_or_default().into(),
            args: parts.collect(),
        }
    }
}

impl From<&Browser> for Launch {
    fn from(browser: &Browser) -> Self {
        Self {
            program: browser.program.clone(),
            args: Vec::new(),
        }
    }
}

pub const DEFAULT_PROFILE: &str = "Default";
/// `Local State` thật nhỏ hơn 1 MB.
const LARGEST_STATE: u64 = 32 << 20;

/// Nơi mỗi hệ điều hành để chương trình và dữ liệu. Tách ra để thử được cả ba hệ trên một máy.
struct Places {
    /// Nơi tìm chương trình theo tên.
    path: Vec<PathBuf>,
    /// Nơi trình duyệt để dữ liệu của người dùng.
    data: PathBuf,
}

/// Một trình duyệt trên một hệ điều hành: chương trình có thể ở đâu, và thư mục dữ liệu.
struct Known {
    id: BrowserId,
    /// So với từng thư mục trong [`Places::path`], cái có trước được chọn.
    programs: &'static [&'static str],
    data: &'static str,
}

#[cfg(any(test, not(any(windows, target_os = "macos"))))]
const LINUX: &[Known] = &[
    Known {
        id: BrowserId::Chrome,
        programs: &["google-chrome-stable", "google-chrome"],
        data: "google-chrome",
    },
    Known {
        id: BrowserId::Chromium,
        programs: &["chromium", "chromium-browser"],
        data: "chromium",
    },
    Known {
        id: BrowserId::Brave,
        programs: &["brave", "brave-browser", "brave-browser-stable"],
        data: "BraveSoftware/Brave-Browser",
    },
];

#[cfg(any(test, windows))]
const WINDOWS: &[Known] = &[
    Known {
        id: BrowserId::Chrome,
        programs: &["Google/Chrome/Application/chrome.exe"],
        data: "Google/Chrome/User Data",
    },
    Known {
        id: BrowserId::Edge,
        programs: &["Microsoft/Edge/Application/msedge.exe"],
        data: "Microsoft/Edge/User Data",
    },
    Known {
        id: BrowserId::Brave,
        programs: &["BraveSoftware/Brave-Browser/Application/brave.exe"],
        data: "BraveSoftware/Brave-Browser/User Data",
    },
    Known {
        id: BrowserId::Chromium,
        programs: &["Chromium/Application/chrome.exe"],
        data: "Chromium/User Data",
    },
];

#[cfg(any(test, target_os = "macos"))]
const MACOS: &[Known] = &[
    Known {
        id: BrowserId::Chrome,
        programs: &["Google Chrome.app/Contents/MacOS/Google Chrome"],
        data: "Google/Chrome",
    },
    Known {
        id: BrowserId::Brave,
        programs: &["Brave Browser.app/Contents/MacOS/Brave Browser"],
        data: "BraveSoftware/Brave-Browser",
    },
    Known {
        id: BrowserId::Edge,
        programs: &["Microsoft Edge.app/Contents/MacOS/Microsoft Edge"],
        data: "Microsoft Edge",
    },
    Known {
        id: BrowserId::Chromium,
        programs: &["Chromium.app/Contents/MacOS/Chromium"],
        data: "Chromium",
    },
];

/// Các trình duyệt dùng được trên máy này.
pub fn installed() -> Vec<Browser> {
    #[cfg(windows)]
    let (known, places) = (WINDOWS, windows_places());
    #[cfg(target_os = "macos")]
    let (known, places) = (MACOS, macos_places());
    #[cfg(not(any(windows, target_os = "macos")))]
    let (known, places) = (LINUX, linux_places());
    find(known, &places)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn linux_places() -> Places {
    let path = env::var_os("PATH").unwrap_or_default();
    let config = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
    let config = config.filter(|p| p.is_absolute());
    Places {
        path: env::split_paths(&path).collect(),
        data: config.unwrap_or_else(|| home().join(".config")),
    }
}

/// Cài cho mọi người dùng thì nằm ở `Program Files`, cài riêng thì nằm trong thư mục của tài khoản.
#[cfg(windows)]
fn windows_places() -> Places {
    let all = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"];
    let found = |name: &str| env::var_os(name).map(PathBuf::from);
    Places {
        path: all.into_iter().filter_map(found).collect(),
        data: found("LOCALAPPDATA").unwrap_or_else(home),
    }
}

#[cfg(target_os = "macos")]
fn macos_places() -> Places {
    Places {
        path: vec!["/Applications".into(), home().join("Applications")],
        data: home().join("Library/Application Support"),
    }
}

fn home() -> PathBuf {
    env::home_dir().unwrap_or_default()
}

fn find(known: &[Known], places: &Places) -> Vec<Browser> {
    let browser = |k: &Known| {
        let mut programs = k.programs.iter();
        let program = programs.find_map(|name| {
            let mut at = places.path.iter().map(|dir| dir.join(name));
            at.find(|p| p.is_file())
        })?;
        Some(Browser {
            id: k.id,
            program,
            profiles: profiles(&places.data.join(k.data)),
        })
    };
    known.iter().filter_map(browser).collect()
}

/// Đọc không được thì coi như chỉ có profile mặc định: trình duyệt tự tạo nó khi mở lần đầu.
fn profiles(data: &Path) -> Vec<Profile> {
    let state = local_state(data).unwrap_or_default();
    let names = state["profile"]["info_cache"].as_object();
    let mut found: Vec<Profile> = names
        .into_iter()
        .flatten()
        .filter(|(directory, _)| is_plain_name(directory))
        .map(|(directory, about)| Profile {
            directory: directory.clone(),
            name: about["name"].as_str().unwrap_or_default().to_owned(),
        })
        .collect();
    let order: Vec<&str> = state["profile"]["profiles_order"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let rank = |p: &Profile| order.iter().position(|d| *d == p.directory);
    found.sort_by_key(|p| (rank(p).unwrap_or(usize::MAX), p.directory.clone()));
    if found.is_empty() {
        found.push(Profile {
            directory: DEFAULT_PROFILE.to_owned(),
            name: String::new(),
        });
    }
    found
}

fn local_state(data: &Path) -> Option<Value> {
    let mut bytes = Vec::new();
    let file = File::open(data.join("Local State")).ok()?;
    file.take(LARGEST_STATE).read_to_end(&mut bytes).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Tên này đi vào dòng lệnh của trình duyệt, nên chỉ nhận một tên thư mục đơn.
fn is_plain_name(directory: &str) -> bool {
    !directory.is_empty()
        && !directory.starts_with(['.', '-'])
        && !directory.contains(['/', '\\'])
        && !directory.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;
    use tempfile::{TempDir, tempdir};

    fn put(root: &Path, file: &str, content: &str) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn machine() -> (TempDir, Places) {
        let dir = tempdir().unwrap();
        let places = Places {
            path: vec![dir.path().join("first"), dir.path().join("second")],
            data: dir.path().join("data"),
        };
        (dir, places)
    }

    fn profile(directory: &str, name: &str) -> Profile {
        Profile {
            directory: directory.into(),
            name: name.into(),
        }
    }

    /// Cùng một máy giả cho cả ba hệ điều hành: chương trình ở đúng chỗ của hệ đó, và hai profile.
    #[test]
    fn each_system_finds_its_browsers_and_their_profiles() {
        for known in [LINUX, WINDOWS, MACOS] {
            let (dir, places) = machine();
            assert!(find(known, &places).is_empty(), "máy chưa cài gì");
            let state = json!({"profile": {
                "info_cache": {
                    "Profile 2": {"name": "Công việc", "user_name": "bi.mat@example.com"},
                    "Default": {"name": "Cá nhân"},
                    "Profile 7": {"name": "Mới"},
                },
                "profiles_order": ["Default", "Profile 2"],
            }});
            for k in known {
                put(dir.path(), &format!("second/{}", k.programs[0]), "");
                let file = format!("data/{}/Local State", k.data);
                put(dir.path(), &file, &state.to_string());
            }
            let found = find(known, &places);
            assert_eq!(found.len(), known.len());
            for (browser, k) in found.iter().zip(known) {
                assert_eq!(browser.id, k.id);
                assert!(browser.program.is_file());
                let expected = [
                    profile("Default", "Cá nhân"),
                    profile("Profile 2", "Công việc"),
                    profile("Profile 7", "Mới"),
                ];
                assert_eq!(browser.profiles, expected);
            }
            assert!(!format!("{found:?}").contains("bi.mat"), "chỉ đọc tên");
        }
    }

    #[test]
    fn a_browser_never_opened_or_with_an_unreadable_file_still_has_one_profile() {
        let (dir, places) = machine();
        put(dir.path(), "first/chromium", "");
        let only = [profile("Default", "")];
        assert_eq!(find(LINUX, &places)[0].profiles, only);
        for broken in ["", "{", "[]", r#"{"profile": {"info_cache": 3}}"#] {
            put(dir.path(), "data/chromium/Local State", broken);
            assert_eq!(find(LINUX, &places)[0].profiles, only, "{broken}");
        }
    }

    #[test]
    fn the_first_program_on_the_path_wins() {
        let (dir, places) = machine();
        put(dir.path(), "second/google-chrome", "");
        put(dir.path(), "second/google-chrome-stable", "");
        put(dir.path(), "first/google-chrome-stable", "");
        let program = &find(LINUX, &places)[0].program;
        assert_eq!(*program, dir.path().join("first/google-chrome-stable"));
    }

    /// Tệp này do chương trình khác ghi, còn tên thư mục thì đi vào dòng lệnh.
    #[test]
    fn odd_profile_directories_are_ignored() {
        let (dir, places) = machine();
        put(dir.path(), "first/brave", "");
        let odd = json!({"profile": {"info_cache": {
            "../../etc": {"name": "a"}, "--load-extension=x": {"name": "b"}, "": {"name": "c"},
            "a\\b": {"name": "d"}, ".": {"name": "e"}, "Profile 1": {"name": "Thật"},
        }}});
        let file = "data/BraveSoftware/Brave-Browser/Local State";
        put(dir.path(), file, &odd.to_string());
        let profiles = &find(LINUX, &places)[0].profiles;
        assert_eq!(*profiles, [profile("Profile 1", "Thật")]);
    }
}
