//! Trình duyệt nhân Chromium và các profile đang có trên máy, để người dùng chọn nơi họ đã đăng nhập.
//!
//! Chỉ đọc **tên, màu và ảnh đại diện** của profile: tệp `Local State` và tệp ảnh mà nó chỉ tới.
//! Không đọc mật khẩu, cookie, email hay lịch sử.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::env;
use std::fs::{self, File};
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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    /// Tên thư mục, dùng cho `--profile-directory`.
    pub directory: String,
    /// Tên người dùng đặt. Trống là trình duyệt chưa chạy lần nào.
    pub name: String,
    /// Màu trình duyệt đặt cho profile, để vẽ chữ cái đầu khi không có ảnh.
    pub colors: Option<Colors>,
    /// Có ảnh đại diện để hỏi [`picture`] hay không.
    pub has_picture: bool,
    #[serde(skip)] // giao diện không cần biết nó nằm ở đâu
    pub(crate) picture: Option<PathBuf>,
}

/// Dạng `#rrggbb`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Colors {
    pub background: String,
    pub text: String,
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
/// Ảnh tài khoản thật cỡ 256 px, chừng 100 KB.
const LARGEST_PICTURE: u64 = 4 << 20;
const WIDEST_PICTURE: u32 = 1024;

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
        .map(|(directory, about)| {
            let picture = picture_file(&data.join(directory), about);
            Profile {
                directory: directory.clone(),
                name: about["name"].as_str().unwrap_or_default().to_owned(),
                colors: colors(about),
                has_picture: picture.is_some(),
                picture,
            }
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
            ..Profile::default()
        });
    }
    found
}

/// Trình duyệt lưu màu là số ARGB có dấu; ta chỉ lấy phần RGB.
fn colors(about: &Value) -> Option<Colors> {
    let hex = |key: &str| Some(format!("#{:06x}", about[key].as_i64()? & 0x00ff_ffff));
    Some(Colors {
        background: hex("default_avatar_fill_color")?,
        text: hex("default_avatar_stroke_color")?,
    })
}

/// Tệp ảnh tài khoản mà trình duyệt đang hiện cho profile này, nếu có.
fn picture_file(folder: &Path, about: &Value) -> Option<PathBuf> {
    // Người dùng tự chọn một hình khác thì trình duyệt không hiện ảnh tài khoản, ta cũng vậy.
    if about["is_using_default_avatar"] == false && about["use_gaia_picture"] != true {
        return None;
    }
    let name = about["gaia_picture_file_name"].as_str()?;
    // Chỉ một tên tệp đơn: không đi ra khỏi thư mục của profile, kể cả kiểu `C:tên` trên Windows.
    let single = is_plain_name(name) && Path::new(name).file_name() == Some(name.as_ref());
    let path = folder.join(name);
    (single && is_picture(&path)).then_some(path)
}

/// Tệp thường, là PNG và không quá lớn. Chương trình khác ghi được vào thư mục này, nên không tin tên tệp.
fn is_picture(path: &Path) -> bool {
    let small = fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && m.len() <= LARGEST_PICTURE);
    let mut head = [0; 24];
    let read = small && File::open(path).is_ok_and(|mut f| f.read_exact(&mut head).is_ok());
    // Chữ ký PNG, rồi khối IHDR với chiều rộng và chiều cao.
    let side = |at: usize| u32::from_be_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    read && head.starts_with(b"\x89PNG\r\n\x1a\n")
        && &head[12..16] == b"IHDR"
        && [side(16), side(20)]
            .iter()
            .all(|n| (1..=WIDEST_PICTURE).contains(n))
}

/// Ảnh đại diện (PNG) của một profile. Chỉ đọc tệp mà chính [`installed`] đã tìm ra,
/// không bao giờ ghép đường dẫn từ dữ liệu được đưa vào.
pub fn picture(browsers: &[Browser], id: BrowserId, directory: &str) -> Option<Vec<u8>> {
    let browser = browsers.iter().find(|b| b.id == id)?;
    let profile = browser.profiles.iter().find(|p| p.directory == directory)?;
    let path = profile.picture.as_deref().filter(|p| is_picture(p))?;
    let mut bytes = Vec::new();
    let file = File::open(path).ok()?;
    file.take(LARGEST_PICTURE).read_to_end(&mut bytes).ok()?;
    Some(bytes)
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
            ..Profile::default()
        }
    }

    /// Đầu một tệp PNG với cỡ đã cho; phần còn lại không được đọc ở đây.
    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes
    }

    #[test]
    fn a_profile_shows_the_account_picture_and_colours_its_browser_shows() {
        let (dir, places) = machine();
        put(dir.path(), "first/chromium", "");
        let shown = json!({"name": "a", "gaia_picture_file_name": "Google Profile Picture.png",
            "is_using_default_avatar": true,
            "default_avatar_fill_color": -1, "default_avatar_stroke_color": -16_743_049});
        let mut chosen_by_hand = shown.clone();
        chosen_by_hand["is_using_default_avatar"] = json!(false);
        let mut asked_for = chosen_by_hand.clone();
        asked_for["use_gaia_picture"] = json!(true);
        let state = json!({"profile": {"info_cache": {
            "Default": shown, "Profile 1": chosen_by_hand, "Profile 2": asked_for,
        }}});
        put(dir.path(), "data/chromium/Local State", &state.to_string());
        for folder in ["Default", "Profile 1", "Profile 2"] {
            let file = dir.path().join("data/chromium").join(folder);
            fs::create_dir_all(&file).unwrap();
            fs::write(file.join("Google Profile Picture.png"), png(256, 256)).unwrap();
        }
        let found = find(LINUX, &places);
        let profiles = &found[0].profiles;
        let has: Vec<bool> = profiles.iter().map(|p| p.has_picture).collect();
        assert_eq!(has, [true, false, true]);
        let colors = profiles[0].colors.as_ref().unwrap();
        assert_eq!((&*colors.background, &*colors.text), ("#ffffff", "#008577"));

        let id = BrowserId::Chromium;
        assert_eq!(picture(&found, id, "Default"), Some(png(256, 256)));
        for (id, directory) in [
            (id, "Profile 1"),
            (id, "Profile 9"),
            (id, "../Default"),
            (BrowserId::Chrome, "Default"),
        ] {
            assert_eq!(picture(&found, id, directory), None, "{directory}");
        }
        let sent = serde_json::to_string(&found).unwrap();
        assert!(!sent.contains("Picture.png"), "không lộ đường dẫn: {sent}");
    }

    /// Tên tệp và nội dung đều do chương trình khác ghi.
    #[test]
    fn odd_picture_files_are_ignored() {
        let (dir, places) = machine();
        put(dir.path(), "first/chromium", "");
        let profile = dir.path().join("data/chromium/Default");
        fs::create_dir_all(&profile).unwrap();
        fs::write(dir.path().join("data/chromium/outside.png"), png(1, 1)).unwrap();
        let too_big = [
            png(4096, 1),
            png(1, 0),
            b"GIF89a".repeat(9),
            png(1, 1)[..20].to_vec(),
        ];
        let has_picture = |file: &str| {
            let about = json!({"gaia_picture_file_name": file});
            let state = json!({"profile": {"info_cache": {"Default": about}}});
            put(dir.path(), "data/chromium/Local State", &state.to_string());
            find(LINUX, &places)[0].profiles[0].has_picture
        };
        for content in too_big {
            fs::write(profile.join("a.png"), content).unwrap();
            assert!(!has_picture("a.png"));
        }
        fs::write(profile.join("a.png"), png(1, 1)).unwrap();
        assert!(has_picture("a.png"));
        for name in ["../outside.png", "", ".", "missing.png"] {
            assert!(!has_picture(name), "{name}");
        }
        #[cfg(unix)]
        {
            let link = profile.join("link.png");
            std::os::unix::fs::symlink(profile.join("a.png"), link).unwrap();
            assert!(!has_picture("link.png"));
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
