//! Môi trường tách riêng cho một nhóm thử: PipeWire, màn hình ảo, trình duyệt, engine, cổng và thư mục đều của riêng nó.
//! Nhờ vậy các nhóm chạy song song được và không đụng máy thật.

use crate::pointer::Pointer;
use crate::site::{self, Log};
use crate::{Res, Suite, lock, pause};
use serde_json::{Value, json};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, Write};
use std::net::TcpStream;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use tempfile::TempDir;
use tungstenite::Message;

pub const EXTENSION: &str = "amhcioodpgpempepjkchdoaodfhaedjg";
/// Tệp chứa số tiến trình của Hyprland riêng, xem `nested.rs`.
pub const NESTED_PID: &str = "hypr.pid";
/// Trang nối tới engine thường mất dưới 3 giây.
const TABS_LIMIT: Duration = Duration::from_secs(30);
const CLI_LIMIT: Duration = Duration::from_secs(60);
/// Dọn theo thứ tự này: trình duyệt trước, âm thanh sau cùng.
const STOP_ORDER: [&str; 9] = [
    "history", "lock", "foot", "chrome", "daemon", "x", "pp", "wp", "pw",
];

pub fn tail(s: &str, chars: usize) -> &str {
    let skip = s.chars().count().saturating_sub(chars);
    s.char_indices().nth(skip).map_or("", |(i, _)| &s[i..])
}

pub fn head(s: &str, chars: usize) -> &str {
    s.char_indices().nth(chars).map_or(s, |(i, _)| &s[..i])
}

// ---------- gọi vbctl ----------

#[derive(Default)]
pub struct Reply {
    pub out: String,
    pub err: String,
    /// Do bản Python dự phòng trả lời.
    python: bool,
}

impl Reply {
    /// Số đo của lượt: dòng JSON cuối ở stderr. `Null` nếu lượt đó không ra chữ.
    pub fn details(&self) -> Value {
        let line = self.err.lines().last().filter(|_| !self.out.is_empty());
        let details = line.and_then(|l| serde_json::from_str(l).ok());
        self.with_our_names(details.unwrap_or_default())
    }

    fn with_our_names(&self, v: Value) -> Value {
        if self.python { with_new_names(v) } else { v }
    }
}

/// Bản Python dự phòng vẫn dùng tên khóa cũ. Dịch ở đây để các bài thử chỉ biết một bộ tên; bỏ cùng lúc với bản đó.
const OLD_NAMES: [(&str, &str); 31] = [
    ("tien_ich", "extensionConnected"),
    ("ban_tien_ich", "extensionVersion"),
    ("dang_thu", "recording"),
    ("dang_xu_ly", "processing"),
    ("trang", "host"),
    ("giay_noi", "recordedSeconds"),
    ("canh_bao", "warnings"),
    ("nghi_thieu", "maybeIncomplete"),
    ("text_muon", "lateText"),
    ("nen_giong", "noiseVoiceLevels"),
    ("bo_im_lang_ms", "skippedSilenceMs"),
    ("nhip_chu", "charsPerSecond"),
    ("hut_tieng", "gaps"),
    ("hut_luc_im", "quietGaps"),
    ("dem_trang_ms", "pageBufferMs"),
    ("dem_dat_ms", "targetBufferMs"),
    ("chuyen_trang", "failover"),
    ("so_doan", "segments"),
    ("chot", "settledBy"),
    ("mo_khoa", "unlockedBy"),
    ("thu_dau_tien", "firstFrame"),
    ("mo_mic", "micOpen"),
    ("ton_dong", "backlog"),
    ("xa", "drain"),
    ("thu_them", "extraCapture"),
    ("tong", "total"),
    ("trang_mo", "pageMicOpen"),
    ("cho_trang_nghe", "pageListening"),
    ("dong_mic", "micClose"),
    ("trang_xu_ly", "pageProcessing"),
    ("cho_on_dinh", "settle"),
];

fn with_new_names(v: Value) -> Value {
    let Value::Object(fields) = v else { return v };
    let renamed = fields.into_iter().map(|(name, value)| {
        let new = OLD_NAMES.iter().find(|(old, _)| *old == name);
        let name = new.map_or(name, |(_, new)| (*new).to_owned());
        (name, with_new_names(value))
    });
    Value::Object(renamed.collect())
}

type Vars = Vec<(String, Option<String>)>;

fn with_vars(command: &mut Command, vars: &Vars) {
    for (name, value) in vars {
        match value {
            Some(v) => command.env(name, v),
            None => command.env_remove(name),
        };
    }
}

#[derive(Clone)]
pub struct Cli {
    exe: PathBuf,
    pub vars: Vars,
}

impl Cli {
    pub fn run(&self, args: &[&str]) -> Res<Reply> {
        let mut command = Command::new(&self.exe);
        command.args(args);
        let (out, err) = self.output(command)?;
        let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_owned();
        Ok(Reply {
            out: text(&out),
            err: text(&err),
            python: self.exe.extension().is_some_and(|e| e == "py"),
        })
    }

    /// Cùng môi trường, nhưng gọi chương trình khác.
    pub fn using(&self, exe: PathBuf) -> Self {
        Self {
            exe,
            vars: self.vars.clone(),
        }
    }

    pub fn background(&self, args: &[&str]) -> JoinHandle<Res<Reply>> {
        let cli = self.clone();
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        thread::spawn(move || {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            cli.run(&args)
        })
    }

    /// Chạy một chương trình khác trong cùng môi trường, trả về stdout.
    pub fn tool(&self, program: &str, args: &[&str]) -> Res<String> {
        let mut command = Command::new(program);
        command.args(args);
        let (out, _) = self.output(command)?;
        Ok(String::from_utf8_lossy(&out).trim().to_owned())
    }

    /// Lệnh sẽ chạy trong môi trường này.
    pub fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        with_vars(&mut command, &self.vars);
        command
    }

    /// Trả về (stdout, stderr). Ghi ra tệp chứ không dùng ống: `wl-copy` để lại một tiến trình giữ ống, đợi ống đóng là đợi mãi.
    fn output(&self, mut command: Command) -> Res<(Vec<u8>, Vec<u8>)> {
        with_vars(&mut command, &self.vars);
        let (mut out, mut err) = (tempfile::tempfile()?, tempfile::tempfile()?);
        let mut child = command
            .stdin(Stdio::null())
            .stdout(out.try_clone()?)
            .stderr(err.try_clone()?)
            .spawn()
            .map_err(|e| format!("không chạy được {:?}: {e}", command.get_program()))?;
        let pid = child.id();
        let (tx, rx) = channel();
        thread::spawn(move || tx.send(child.wait()));
        let Ok(done) = rx.recv_timeout(CLI_LIMIT) else {
            signal("-KILL", &pid.to_string());
            return Err(format!("quá 60 giây: {command:?}").into());
        };
        done?;
        let read = |file: &mut File| -> Res<Vec<u8>> {
            let mut bytes = Vec::new();
            file.rewind()?;
            file.read_to_end(&mut bytes)?;
            Ok(bytes)
        };
        Ok((read(&mut out)?, read(&mut err)?))
    }
}

pub fn join(job: JoinHandle<Res<Reply>>) -> Res<Reply> {
    job.join().map_err(|_| "luồng gọi lệnh bị hỏng")?
}

/// Một tab mở thêm.
pub struct Tab {
    id: String,
    devtools: String,
}

fn read_answer(mut socket: tungstenite::WebSocket<TcpStream>, page: &str) -> Res<Value> {
    let Message::Text(answer) = socket.read()? else {
        return Err("DevTools trả lời lạ".into());
    };
    let answer: Value = serde_json::from_str(&answer)?;
    let result = &answer["result"];
    if result["exceptionDetails"].is_null() {
        Ok(result["result"]["value"].clone())
    } else {
        Err(format!("mã trong trang {page} bị lỗi: {}", result["result"]).into())
    }
}

/// Mã ghép cặp của một trang giả.
fn token_of(name: &str) -> String {
    format!("e2e-{name}")
}

fn signal(kind: &str, target: &str) {
    let _ = Command::new("kill")
        .args([kind, "--", target])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

// ---------- phần dùng chung với bộ dọn khi Ctrl+C ----------

pub struct Shared {
    dir: PathBuf,
    procs: Mutex<Vec<(&'static str, Child)>>,
    pub out: Mutex<Vec<String>>,
    pub bad: AtomicUsize,
    /// Đang dọn: không cho mở thêm tiến trình nào.
    stopping: AtomicBool,
    /// Trình duyệt do engine hay `vbctl` mở, nên không có trong `procs`.
    engine_opens_browser: bool,
    /// Nhật ký của engine, giữ lại vì thư mục tạm bị xóa khi nhóm xong.
    pub engine_log: Mutex<String>,
}

impl Shared {
    pub fn log_of(&self, name: &str) -> String {
        std::fs::read(self.dir.join(format!("{name}.log")))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default()
    }

    pub fn stop(&self) {
        if self.engine_opens_browser {
            // Nhận ra nó bằng đúng thư mục tạm của nhóm này.
            let profile = format!("--user-data-dir={}/", self.dir.display());
            let _ = Command::new("pkill").args(["-f", "--", &profile]).status();
        }
        self.stopping.store(true, Ordering::Relaxed);
        let mut procs = lock(&self.procs);
        // Tên không có trong danh sách thì tắt sau cùng, không bỏ sót cái nào.
        let last = STOP_ORDER.len();
        let order = |name: &str| STOP_ORDER.iter().position(|n| *n == name).unwrap_or(last);
        procs.sort_by_key(|(name, _)| order(name));
        for (_, child) in procs.iter_mut() {
            stop_group(child, "-TERM", Duration::from_secs(5));
        }
        procs.clear();
        // Hyprland riêng do Hyprland thật mở hộ, nên không phải tiến trình con của ta.
        if let Ok(pid) = std::fs::read_to_string(self.dir.join(NESTED_PID)) {
            signal("-TERM", pid.trim());
            pause(500);
        }
    }

    pub fn remove_files(&self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

pub fn wait(child: &mut Child, limit: Duration) -> bool {
    let end = Instant::now() + limit;
    loop {
        if !matches!(child.try_wait(), Ok(None)) {
            return true;
        }
        if Instant::now() > end {
            return false;
        }
        pause(10);
    }
}

fn stop_group(child: &mut Child, kind: &str, limit: Duration) {
    if !matches!(child.try_wait(), Ok(None)) {
        return;
    }
    let group = format!("-{}", child.id());
    signal(kind, &group);
    if !wait(child, limit) {
        signal("-KILL", &group);
        let _ = child.wait();
    }
}

// ---------- môi trường ----------

pub struct Options<'a> {
    pub slot: u16,
    /// `tên.tệp?tham số`: mỗi trang giả một tên miền `tên.localhost`.
    pub pages: &'a [String],
    /// Chrome mở khóa âm thanh sẵn, để không phải bấm vào trang.
    pub autoplay: bool,
    /// Extension như thể cài từ Chrome Web Store: phải bấm đồng ý mới chạy.
    pub from_store: bool,
    pub tail: Option<&'a str>,
    pub place: Place,
}

/// Nhóm thử chạy ở đâu.
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    /// Màn hình ảo, không ai thấy.
    Virtual,
    /// Hyprland thật, workspace ẩn; chỉ âm thanh và profile là tách riêng.
    RealDesktop,
    /// Một Hyprland riêng trong workspace ẩn. Nhóm thử tự dựng phần nó cần.
    NestedDesktop,
}

pub struct Env<'a> {
    pub suite: &'a Suite,
    pub shared: Arc<Shared>,
    pub cli: Cli,
    /// Tên trang -> địa chỉ, chưa có `#voice-bridge`.
    pub pages: Vec<(String, String)>,
    pub heard: Log,
    pub port: u16,
    pub tail_only: bool,
    devtools: u16,
    audio_vars: Vars,
    _dir: TempDir,
}

impl Drop for Env<'_> {
    fn drop(&mut self) {
        self.shared.stop();
        *lock(&self.shared.engine_log) = self.shared.log_of("daemon");
    }
}

impl<'a> Env<'a> {
    /// `register` nhận phần dùng chung ngay từ đầu, để dọn được cả khi khởi động dở dang.
    pub fn start(
        suite: &'a Suite,
        options: &Options<'_>,
        register: impl FnOnce(&Arc<Shared>),
    ) -> Res<Self> {
        let dir = tempfile::Builder::new().prefix("voice-bridge-").tempdir()?;
        let root = dir.path().to_path_buf();
        let slot = options.slot;
        // Mỗi loại một dải riêng, đủ cho 50 nhóm: hai lần chạy (thường và `--src`) không đụng nhau.
        let (port, web, devtools) = (18_800 + slot, 18_900 + 2 * slot, 19_100 + slot);
        let display = format!(":{}", 130 + slot);
        let shared = Arc::new(Shared {
            dir: root.clone(),
            procs: Mutex::default(),
            out: Mutex::default(),
            bad: AtomicUsize::new(0),
            stopping: AtomicBool::new(false),
            engine_opens_browser: options.place != Place::Virtual,
            engine_log: Mutex::default(),
        });
        register(&shared);

        let at = |name: &str| root.join(name).display().to_string();
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(root.join("rt"))?;
        let set = |k: &str, v: String| (k.to_owned(), Some(v));
        let unset = |k: &str| (k.to_owned(), None);
        let mut vars: Vars = vec![
            set("VOICE_BRIDGE_SOCK", at("s")),
            set("VOICE_BRIDGE_PORT", port.to_string()),
            set("VOICE_BRIDGE_STATS", at("stats")),
            set("VOICE_BRIDGE_EXT", at("ext")),
            set("VOICE_BRIDGE_SETTINGS", at("settings.json")),
            set("VOICE_BRIDGE_LOGS", at("logs")),
            set("VOICE_BRIDGE_UPDATES", String::new()), // bài thử không gọi ra ngoài
            set("VOICE_BRIDGE_SITES", String::new()),   // không mở trang thật
            set("VOICE_BRIDGE_TALK_KEY", String::new()), // không giành phím của máy thật
            set("PIPEWIRE_RUNTIME_DIR", at("rt")),
            set("PULSE_RUNTIME_PATH", at("rt/pulse")),
            set("PULSE_SERVER", format!("unix:{}/pulse/native", at("rt"))),
            set("DBUS_SESSION_BUS_ADDRESS", "disabled:".into()),
        ];
        if let Some(tail) = options.tail {
            vars.push(set("VOICE_BRIDGE_TAIL", tail.to_owned()));
        }
        let mut audio_vars = vars.clone();
        let own_screen = [
            set("XDG_RUNTIME_DIR", at("rt")),
            set("DISPLAY", display.clone()),
            set("XDG_SESSION_TYPE", "x11".into()),
        ];
        audio_vars.extend(own_screen.clone());
        if options.place != Place::RealDesktop {
            vars.extend(own_screen);
            vars.push(unset("WAYLAND_DISPLAY"));
            vars.push(unset("HYPRLAND_INSTANCE_SIGNATURE"));
        }

        copy_extension(
            &suite.src.join("ext"),
            &root.join("ext"),
            port,
            options.from_store,
        )?;
        std::fs::create_dir_all(root.join("p/Default"))?;
        // Tắt chế độ này thì tiện ích bị vô hiệu sau khi nạp lại.
        std::fs::write(
            root.join("p/Default/Preferences"),
            r#"{"extensions":{"ui":{"developer_mode":true}}}"#,
        )?;

        let heard = site::serve(web, suite.root.join("test/www"))?;
        let pages = options
            .pages
            .iter()
            .filter_map(|p| p.split_once('.'))
            .map(|(name, page)| {
                (
                    name.to_owned(),
                    format!("http://{name}.localhost:{web}/{page}"),
                )
            })
            .collect();
        let mut env = Self {
            suite,
            shared,
            cli: Cli {
                exe: suite.exe.clone(),
                vars,
            },
            pages,
            heard,
            port,
            tail_only: options.tail.is_some(),
            devtools,
            audio_vars,
            _dir: dir,
        };
        env.write_settings(&json!({}))?;
        if options.place == Place::NestedDesktop {
            return Ok(env);
        }
        env.start_audio()?;
        env.spawn(
            "x",
            &[
                "Xvfb",
                &display,
                "-screen",
                "0",
                "1280x900x24",
                "-nolisten",
                "tcp",
            ],
        )?;
        pause(600);
        env.start_daemon()?;
        env.open_browser(options.place, options.autoplay)?;
        Ok(env)
    }

    pub fn start_audio(&self) -> Res {
        self.spawn_audio("pw", &["pipewire"])?;
        pause(400);
        self.spawn_audio("wp", &["wireplumber", "--profile=policy"])?;
        self.spawn_audio("pp", &["pipewire-pulse"])
    }

    /// Lệnh mở trình duyệt có extension, với dữ liệu riêng của nhóm này.
    pub fn browser_command(&self, place: Place, autoplay: bool) -> Vec<String> {
        let platform = if place == Place::Virtual {
            "x11"
        } else {
            "wayland"
        };
        let mut command = vec![
            "chromium".to_owned(),
            format!("--ozone-platform={platform}"),
            "--password-store=basic".into(),
            format!("--user-data-dir={}", self.path("p")),
            "--no-first-run".into(),
            format!("--load-extension={}", self.path("ext")),
            "--use-fake-ui-for-media-stream".into(),
            format!("--remote-debugging-port={}", self.devtools),
            "--remote-allow-origins=*".into(),
        ];
        if autoplay && place != Place::RealDesktop {
            command.push("--autoplay-policy=no-user-gesture-required".into());
        }
        command
    }

    /// Mở trình duyệt có extension, rồi các trang chat giả.
    pub fn open_browser(&mut self, place: Place, autoplay: bool) -> Res {
        let mut browser = self.browser_command(place, autoplay);
        if place == Place::RealDesktop {
            self.set("VOICE_BRIDGE_BROWSER", &browser.join(" "));
            for (_, url) in self.pages.clone() {
                let r = self.cli.run(&["open", &url])?;
                self.say(format!("    {} {}", r.out, r.err));
                pause(500);
            }
            self.wait_tabs()?;
            return Ok(());
        }
        browser.push("about:blank".into());
        let browser: Vec<&str> = browser.iter().map(String::as_str).collect();
        self.spawn("chrome", &browser)?;
        // Mở trang sau khi extension đã sẵn sàng, nếu không mã của nó có thể không kịp vào trang.
        let begun = Instant::now();
        while let Err(why) = self.target("sw") {
            self.browser_alive()?;
            if begun.elapsed() > TABS_LIMIT {
                let log = self.shared.log_of("chrome");
                let log = tail(&log, 600);
                return Err(format!("extension không chạy trong Chromium: {why}; {log}").into());
            }
            pause(100);
        }
        self.pair_pages()?;
        // Lần lượt từng trang: engine thử trang theo thứ tự nối, nên thứ tự phải cố định.
        for (i, (name, url)) in self.pages.iter().enumerate() {
            self.open_tab(&format!("{url}#voice-bridge={}", token_of(name)))?;
            self.wait_for(&self.pages[..=i])?;
        }
        Ok(())
    }

    /// Ghi mã ghép cặp của các trang giả, như thể engine đã tự mở chúng.
    fn pair_pages(&self) -> Res {
        let pages = self.pages.iter().map(|(name, _)| {
            let opened = json!({"window": "", "token": token_of(name)});
            (format!("{name}.localhost"), opened)
        });
        let pages: serde_json::Map<String, Value> = pages.collect();
        let file = format!("{}.pages", self.socket());
        Ok(std::fs::write(file, Value::Object(pages).to_string())?)
    }

    /// Mở một tab qua DevTools.
    pub fn open_tab(&self, url: &str) -> Res<Tab> {
        let tab = self.devtools_http("PUT", &format!("/json/new?{}", escape(url)))?;
        let field = |name: &str| tab[name].as_str().map(str::to_owned);
        Ok(Tab {
            id: field("id").ok_or("DevTools không cho mã của tab")?,
            devtools: field("webSocketDebuggerUrl").ok_or("DevTools không cho địa chỉ của tab")?,
        })
    }

    pub fn close_tab(&self, tab: &Tab) -> Res {
        let mut stream = TcpStream::connect(("127.0.0.1", self.devtools))?;
        let host = format!("127.0.0.1:{}", self.devtools);
        write!(
            stream,
            "GET /json/close/{} HTTP/1.1\r\nhost: {host}\r\nconnection: close\r\n\r\n",
            tab.id
        )?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        BufReader::new(stream).read_line(&mut String::new())?;
        Ok(())
    }

    /// Như `js`, cho đúng một tab: hai tab có thể cùng tên miền.
    pub fn js_in(&self, tab: &Tab, code: &str) -> Res<Value> {
        read_answer(self.evaluate(&tab.devtools, code)?, &tab.id)
    }

    fn browser_alive(&self) -> Res {
        let mut procs = lock(&self.shared.procs);
        let browser = procs.iter_mut().find(|(n, _)| *n == "chrome");
        match browser.map(|(_, child)| child.try_wait()) {
            None | Some(Ok(None)) => Ok(()),
            Some(gone) => {
                drop(procs);
                let log = self.shared.log_of("chrome");
                Err(format!("Chromium đã tắt ({gone:?}): {}", tail(&log, 600)).into())
            }
        }
    }

    // ---------- tiến trình ----------

    pub fn set(&mut self, name: &str, value: &str) {
        self.cli
            .vars
            .push((name.to_owned(), Some(value.to_owned())));
    }

    /// Ghi tệp cài đặt của nhóm này, như giao diện ghi. Người dùng thử đã qua màn hình đầu; trang nào mở thì theo `VOICE_BRIDGE_SITES`.
    pub fn write_settings(&self, settings: &Value) -> Res {
        let mut all = json!({"agreedTo": 1, "sources": []});
        for (name, value) in settings.as_object().into_iter().flatten() {
            all[name] = value.clone();
        }
        Ok(std::fs::write(self.path("settings.json"), all.to_string())?)
    }

    pub fn unset(&mut self, name: &str) {
        self.cli.vars.push((name.to_owned(), None));
    }

    /// Địa chỉ của trang chat giả đầu tiên.
    pub fn first_page(&self) -> Res<String> {
        let first = self.pages.first().map(|(_, url)| url.clone());
        first.ok_or_else(|| "nhóm này không có trang nào".into())
    }

    pub fn devtools_port(&self) -> u16 {
        self.devtools
    }

    pub fn path(&self, name: &str) -> String {
        self.shared.dir.join(name).display().to_string()
    }

    /// Chuột ảo trong Hyprland riêng.
    pub fn pointer(&self) -> Res<Pointer> {
        let screen = self
            .cli
            .vars
            .iter()
            .rev()
            .find(|(name, _)| name == "WAYLAND_DISPLAY");
        let screen = screen.and_then(|(_, value)| value.as_deref());
        Pointer::connect(
            &self
                .shared
                .dir
                .join("rt")
                .join(screen.ok_or("không có Wayland")?),
        )
    }

    pub fn socket(&self) -> String {
        self.path("s")
    }

    pub fn spawn(&self, name: &'static str, command: &[&str]) -> Res {
        self.launch(name, command, &self.cli.vars)
    }

    fn spawn_audio(&self, name: &'static str, command: &[&str]) -> Res {
        self.launch(name, command, &self.audio_vars)
    }

    fn launch(&self, name: &'static str, command: &[&str], vars: &Vars) -> Res {
        let log: File = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.path(&format!("{name}.log")))?;
        let (program, args) = command.split_first().ok_or("thiếu tên chương trình")?;
        let mut command = Command::new(program);
        with_vars(&mut command, vars);
        // Giữ khóa từ trước khi mở: bộ dọn không bao giờ thấy một tiến trình đã chạy mà chưa ghi sổ.
        let mut procs = lock(&self.shared.procs);
        if self.shared.stopping.load(Ordering::Relaxed) {
            return Err("đang dừng".into());
        }
        let child = command
            .args(args)
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .process_group(0) // tắt được cả nhóm, kể cả tiến trình con của nó
            .spawn()
            .map_err(|e| format!("không chạy được {program}: {e}"))?;
        procs.push((name, child));
        Ok(())
    }

    pub fn start_daemon(&self) -> Res {
        let command: Vec<&str> = self.suite.engine.iter().map(String::as_str).collect();
        self.spawn("daemon", &command)?;
        for _ in 0..100 {
            // Có tệp chưa đủ: engine vừa bị giết để lại tệp socket cũ.
            if UnixStream::connect(self.socket()).is_ok() {
                return Ok(());
            }
            pause(50);
        }
        let log = self.shared.log_of("daemon");
        Err(format!("engine không chạy: {}", tail(&log, 300)).into())
    }

    pub fn daemon_pid(&self) -> Res<u32> {
        let procs = lock(&self.shared.procs);
        let daemon = procs.iter().rev().find(|(n, _)| *n == "daemon");
        Ok(daemon.ok_or("engine chưa chạy")?.1.id())
    }

    /// Gửi tín hiệu tới engine và đợi nó tắt.
    pub fn stop_daemon(&self, kind: &str) -> Res {
        self.stop("daemon", kind)
    }

    /// Như khi người dùng tắt hẳn Chrome.
    pub fn stop_browser(&self) -> Res {
        self.stop("chrome", "-KILL")
    }

    fn stop(&self, name: &str, kind: &str) -> Res {
        let mut procs = lock(&self.shared.procs);
        let i = procs.iter().rposition(|(n, _)| *n == name);
        let (_, mut child) = procs.remove(i.ok_or_else(|| format!("{name} chưa chạy"))?);
        drop(procs);
        signal(kind, &format!("-{}", child.id()));
        if wait(&mut child, Duration::from_secs(8)) {
            return Ok(());
        }
        stop_group(&mut child, "-KILL", Duration::from_secs(1));
        Err(format!("{name} không tắt sau 8 giây khi nhận {kind}").into())
    }

    /// Hỏi thẳng engine qua socket, một dòng hỏi và một dòng trả lời.
    pub fn ask(&self, request: &Value) -> Res<Value> {
        let mut socket = UnixStream::connect(self.socket())?;
        writeln!(socket, "{request}")?;
        let mut line = String::new();
        BufReader::new(socket).read_line(&mut line)?;
        Ok(serde_json::from_str(&line)?)
    }

    // ---------- trang ----------

    pub fn status(&self) -> Res<Value> {
        let r = self.cli.run(&["status"])?;
        let status = serde_json::from_str(&r.out);
        let status = status.map_err(|e| format!("status: {e}; {}", r.err))?;
        Ok(r.with_our_names(status))
    }

    /// Đợi mọi trang nối tới engine; trả về đã đợi bao nhiêu giây.
    pub fn wait_tabs(&self) -> Res<f64> {
        self.wait_for(&self.pages)
    }

    fn wait_for(&self, pages: &[(String, String)]) -> Res<f64> {
        let begun = Instant::now();
        let mut reloaded = false;
        loop {
            let status = self.status().unwrap_or_default();
            let missing: Vec<&str> = pages
                .iter()
                .map(|(name, _)| name.as_str())
                .filter(|name| status["tab"][format!("{name}.localhost")].is_null())
                .collect();
            if missing.is_empty() {
                pause(300);
                return Ok(begun.elapsed().as_secs_f64());
            }
            self.browser_alive()?;
            if begun.elapsed() > TABS_LIMIT {
                let log = self.shared.log_of("chrome");
                let missing = missing.join(", ");
                return Err(
                    format!("trang không nối tới engine: {missing}; {}", tail(&log, 600)).into(),
                );
            }
            if begun.elapsed() > TABS_LIMIT / 3 && !reloaded {
                reloaded = true;
                for name in missing {
                    let seen = self.js(name, "sessionStorage.voiceBridge||'chua tiem'");
                    self.say(format!(
                        "    (chú ý: {name} chưa nối, tải lại; mã tiện ích trong trang: {seen:?})"
                    ));
                    let _ = self.js_forget(name, "location.reload()");
                }
            }
            pause(100);
        }
    }

    /// Chạy mã trong trang `name` (`sw`: service worker của extension, `welcome`: trang xin đồng ý) và lấy giá trị về.
    pub fn js(&self, name: &str, code: &str) -> Res<Value> {
        read_answer(self.devtools_of(name, code)?, name)
    }

    /// Như `js`, cho mã làm trang tải lại: trang có thể không kịp trả lời.
    pub fn js_forget(&self, name: &str, code: &str) -> Res {
        drop(self.devtools_of(name, code)?.read());
        Ok(())
    }

    fn devtools_of(&self, name: &str, code: &str) -> Res<tungstenite::WebSocket<TcpStream>> {
        self.evaluate(&self.target(name)?, code)
    }

    fn evaluate(&self, url: &str, code: &str) -> Res<tungstenite::WebSocket<TcpStream>> {
        let params = json!({"expression": code, "returnByValue": true});
        self.command(url, "Runtime.evaluate", &params)
    }

    /// Gõ chữ vào ô đang có con trỏ, bằng phím mà trang thấy là phím thật.
    pub fn type_for_real(&self, name: &str, text: &str) -> Res {
        let url = self.target(name)?;
        for c in text.chars() {
            let key = json!({"type": "keyDown", "text": c.to_string(), "key": c.to_string()});
            self.command(&url, "Input.dispatchKeyEvent", &key)?.read()?;
        }
        Ok(())
    }

    fn command(
        &self,
        url: &str,
        method: &str,
        params: &Value,
    ) -> Res<tungstenite::WebSocket<TcpStream>> {
        let stream = TcpStream::connect(("127.0.0.1", self.devtools))?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        let (mut socket, _) = tungstenite::client(url, stream).map_err(|e| e.to_string())?;
        let ask = json!({"id": 1, "method": method, "params": params});
        socket.send(Message::text(ask.to_string()))?;
        Ok(socket)
    }

    /// Địa chỉ DevTools của một trang.
    fn target(&self, name: &str) -> Res<String> {
        let host = format!("{name}.localhost");
        let targets = self.devtools_http("GET", "/json")?;
        let target = targets.as_array().into_iter().flatten().find(|t| {
            let url = t["url"].as_str().unwrap_or_default();
            match name {
                "sw" => t["type"] == "service_worker" && url.contains(EXTENSION),
                "welcome" => url.ends_with(&format!("{EXTENSION}/welcome.html")),
                _ => url.contains(&host),
            }
        });
        let url = target.and_then(|t| t["webSocketDebuggerUrl"].as_str());
        Ok(url
            .ok_or_else(|| {
                let open = targets.as_array().into_iter().flatten();
                let open: Vec<&str> = open.filter_map(|t| t["url"].as_str()).collect();
                format!("không thấy trang {name} trong trình duyệt; đang có {open:?}")
            })?
            .to_owned())
    }

    fn devtools_http(&self, method: &str, path: &str) -> Res<Value> {
        let mut stream = TcpStream::connect(("127.0.0.1", self.devtools))?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        write!(
            stream,
            "{method} {path} HTTP/1.1\r\nhost: 127.0.0.1:{}\r\n\r\n",
            self.devtools
        )?;
        let mut reader = BufReader::new(stream);
        let (mut line, mut length) = (String::new(), 0);
        while reader.read_line(&mut line)? > 0 && !line.trim().is_empty() {
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                length = value.trim().parse()?;
            }
            line.clear();
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body)?;
        serde_json::from_slice(&body)
            .map_err(|e| format!("{path}: {e}: {}", String::from_utf8_lossy(&body)).into())
    }

    // ---------- ghi kết quả ----------

    pub fn say(&self, line: impl Into<String>) {
        lock(&self.shared.out).push(line.into());
    }

    pub fn check(&self, name: &str, ok: bool, note: impl AsRef<str>) {
        self.shared
            .bad
            .fetch_add(usize::from(!ok), Ordering::Relaxed);
        let note = match note.as_ref() {
            "" => String::new(),
            n => format!("  [{n}]"),
        };
        let mark = if ok { "ĐẠT " } else { "HỎNG" };
        self.say(format!("  {mark} {name}{note}"));
    }

    /// Lượt phải trả đúng câu `want`. Sai thì ghi cả hai câu và lời báo lỗi.
    pub fn check_text(&self, name: &str, r: &Reply, want: &str) {
        let note = if r.out == want {
            String::new()
        } else {
            format!("{} | {want} | {}", r.out, tail(&r.err, 160))
        };
        self.check(name, r.out == want, note);
    }
}

/// Mã hóa một địa chỉ để đặt vào trong một địa chỉ khác.
fn escape(url: &str) -> String {
    url.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'/' | b':' | b'-' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn copy_dir(from: &Path, to: &Path) -> Res {
    std::fs::create_dir(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (from, to) = (entry.path(), to.join(entry.file_name()));
        if from.is_dir() {
            copy_dir(&from, &to)?;
        } else {
            std::fs::copy(from, to)?;
        }
    }
    Ok(())
}

/// Extension của mã đang thử, thêm quyền chạy trên trang giả và đổi sang cổng của nhóm này.
fn copy_extension(from: &Path, to: &Path, port: u16, from_store: bool) -> Res {
    copy_dir(from, to)?;
    let path = to.join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    let fake = json!("http://*.localhost/*");
    let add = |list: &mut Value| {
        if let Some(list) = list.as_array_mut() {
            list.push(fake.clone());
        }
    };
    add(&mut manifest["host_permissions"]);
    for script in manifest["content_scripts"]
        .as_array_mut()
        .into_iter()
        .flatten()
    {
        add(&mut script["matches"]);
    }
    std::fs::write(&path, manifest.to_string())?;
    let path = to.join("background.js");
    let code = std::fs::read_to_string(&path)?;
    if !code.contains("8766") {
        return Err("không thấy cổng 8766 trong background.js để đổi".into());
    }
    std::fs::write(&path, code.replace("8766", &port.to_string()))?;
    if from_store {
        // Bản nạp tay không hỏi đồng ý; đổi chữ này thì nó tưởng mình được cài theo cách khác.
        const BY_HAND: &str = "installType === 'development'";
        for name in ["background.js", "welcome.js"] {
            let path = to.join(name);
            let code = std::fs::read_to_string(&path)?;
            if !code.contains(BY_HAND) {
                return Err(format!("không thấy chỗ xét cách cài trong {name} để đổi").into());
            }
            std::fs::write(&path, code.replace(BY_HAND, "installType === 'khac'"))?;
        }
    }
    std::fs::set_permissions(to, std::fs::Permissions::from_mode(0o700))?;
    Ok(())
}
