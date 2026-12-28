//! Cả đường ống trên máy Windows và macOS của CI: engine thật, extension thật, trang giả `test/www/d.html` trong một cửa sổ ẩn, và một
//! tệp âm thanh thay cho micro. Chạy cùng `pnpm rust:chat-windows`. Linux có `cargo e2e`.
//!
//! Cần `VOICE_BRIDGE_TEST_BROWSER`: trình duyệt còn nhận `--load-extension` (Chrome for Testing; Chrome bản thường đã bỏ), và `ffmpeg`.
#![cfg(any(windows, target_os = "macos"))]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    reason = "bài thử: hỏng thì panic là đúng; số đo để đọc trên CI"
)]

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};
use tokio_tungstenite::tungstenite;
use voice_bridge_engine::browsers::Launch;
use voice_bridge_engine::desktop::{self, ChatWindow};
use voice_bridge_native::chat_windows as native;

const SPOKEN: &str = "one two three";
const HOST: &str = "ok.localhost";
const TOKEN: &str = "pipeline-test";
/// Trang mà người dùng đã chặn micro trong cài đặt trình duyệt từ trước.
const BLOCKED: &str = "blocked.localhost";

fn repository(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

/// Tiếng mẫu có tám "từ", từ thứ n là một nốt cao `300 + 70n` Hz.
const WORDS: u32 = 8;
const RATE: u32 = 48_000;

/// Nghe lại tiếng trang gửi, như một máy chủ nhận dạng: giải nén bằng ffmpeg, mỗi đoạn có tiếng là một từ, biết từ nào nhờ cao độ.
/// Một từ bị đứt làm đôi vẫn là một từ; mất một từ thì thấy ngay.
fn words_in(audio: &[u8]) -> Vec<usize> {
    let mut ffmpeg = Command::new("ffmpeg")
        .args(["-v", "error", "-i", "pipe:0", "-f", "s16le", "-ac", "1"])
        .args(["-ar", &RATE.to_string(), "pipe:1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let (mut input, audio) = (ffmpeg.stdin.take().unwrap(), audio.to_vec());
    thread::spawn(move || input.write_all(&audio)); // luồng riêng: ống ra đầy thì không kẹt nhau
    let pcm = ffmpeg.wait_with_output().unwrap().stdout;
    let samples: Vec<i16> = (pcm.as_chunks::<2>().0.iter())
        .map(|bytes| i16::from_le_bytes(*bytes))
        .collect();
    let (mut words, mut sound) = (Vec::new(), Vec::new());
    let silence = [0i16; 480];
    for frame in samples.chunks(480).chain([&silence[..]]) {
        if frame.iter().any(|sample| sample.unsigned_abs() > 2000) {
            sound.extend_from_slice(frame);
        } else if !sound.is_empty() {
            // Đo ở nửa giữa: hai mép còn lẫn chút lặng, làm nốt nghe trầm đi. Đổi dấu hai lần mỗi chu kỳ.
            let middle = &sound[sound.len() / 4..sound.len() * 3 / 4];
            let crossings = middle.windows(2).filter(|p| (p[0] < 0) != (p[1] < 0));
            let hertz = crossings.count() * (RATE as usize / 2) / middle.len();
            let word = hertz.saturating_sub(265) / 70;
            // Đoạn ngắn hơn 100 ms không phải một từ.
            if sound.len() > RATE as usize / 10 && words.last() != Some(&word) {
                words.push(word);
            }
            sound.clear();
        }
    }
    words
}

/// Trang giả, và "máy chủ nhận dạng" của nó: nghe được đủ nhiều tiếng thì trả [`SPOKEN`].
fn serve() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    // Thêm vào trang giả: lúc gửi tiếng thì nói luôn nó tưởng mình đang hiện hay ẩn, để đọc trong nhật ký.
    let report = "<script>const send=window.fetch;window.fetch=(url,init)=>send(url==='/asr'?'/asr?'+document.visibilityState:url,init)</script>";
    let page = std::fs::read_to_string(repository("test/www/d.html")).unwrap() + report;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let page = page.clone();
            thread::spawn(move || answer(stream, &page)); // trình duyệt bỏ ngang kết nối là chuyện thường
        }
    });
    port
}

fn answer(mut stream: TcpStream, page: &str) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let (mut line, mut length) = (String::new(), 0);
    reader.read_line(&mut line)?;
    println!("  máy chủ giả: {}", line.trim()); // trang có tải không, và có gửi tiếng không
    loop {
        let mut header = String::new();
        reader.read_line(&mut header)?;
        if let Some(value) = header.to_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap_or(0);
        }
        if header.trim().is_empty() {
            break;
        }
    }
    let body = if line.starts_with("POST") {
        let mut heard = vec![0; length];
        reader.read_exact(&mut heard)?;
        let words = words_in(&heard);
        println!("  trang gửi {length} byte âm thanh, nghe ra các từ {words:?}");
        // Thiếu từ thì không trả chữ, nên lượt đó hỏng.
        let complete = words.iter().copied().eq(0..WORDS as usize);
        if complete { SPOKEN } else { "" }.to_owned()
    } else {
        page.to_owned()
    };
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body.as_bytes())
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Extension của mã đang thử, thêm quyền chạy trên trang giả và đổi sang cổng của bài thử, như `cargo e2e`.
fn copy_extension(to: &Path, port: u16) {
    copy_dir(&repository("ext"), to);
    let path = to.join("manifest.json");
    let mut manifest: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let fake = json!("http://*.localhost/*");
    manifest["host_permissions"]
        .as_array_mut()
        .unwrap()
        .push(fake.clone());
    for script in manifest["content_scripts"].as_array_mut().unwrap() {
        script["matches"].as_array_mut().unwrap().push(fake.clone());
    }
    std::fs::write(&path, manifest.to_string()).unwrap();
    let path = to.join("background.js");
    let code = std::fs::read_to_string(&path).unwrap();
    assert!(code.contains("8766"), "không thấy cổng để đổi");
    std::fs::write(&path, code.replace("8766", &port.to_string())).unwrap();
}

/// Tám "từ", mỗi từ 250 ms tiếng, cách nhau 100 ms lặng, WAV 16 bit một kênh. Một âm đều liên tục thì bị coi là tiếng ồn nền.
fn write_tone(path: &Path) {
    let (word, gap) = (RATE / 4, RATE / 10);
    let samples: Vec<u8> = (0..(word + gap) * WORDS)
        .flat_map(|n| {
            let t = f64::from(n) / f64::from(RATE);
            let pitch = f64::from(300 + (n / (word + gap)) * 70);
            let loud = if n % (word + gap) < word {
                9_000.0
            } else {
                0.0
            };
            #[allow(clippy::cast_possible_truncation, reason = "biên độ nằm trong i16")]
            let sample = ((t * pitch * std::f64::consts::TAU).sin() * loud) as i16;
            sample.to_le_bytes()
        })
        .collect();
    let size = u32::try_from(samples.len()).unwrap();
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + size).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes()); // PCM
    wav.extend(1u16.to_le_bytes()); // một kênh
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(size.to_le_bytes());
    wav.extend(samples);
    std::fs::write(path, wav).unwrap();
}

/// `vbctl` với socket, cổng và thư mục riêng của bài thử.
struct Cli(Vec<(&'static str, String)>);

impl Cli {
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_vbctl"));
        command.args(args).envs(self.0.iter().cloned());
        command
    }

    fn run(&self, args: &[&str]) -> (bool, String, String) {
        let out = self.command(args).output().unwrap();
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
        (out.status.success(), text(&out.stdout), text(&out.stderr))
    }
}

/// Tắt tiến trình khi bài thử xong, dù đạt hay hỏng.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Engine, cách hỏi nó, nhật ký của nó, và trình duyệt (tắt sau khi đã hỏi xong trạng thái).
struct Engine<'a>(Running, &'a Cli, PathBuf, Option<Running>);

impl Drop for Engine<'_> {
    fn drop(&mut self) {
        // In cả khi đạt: trạng thái, số đo và cảnh báo của engine chỉ đọc được ở đây.
        println!("--- trạng thái lúc dừng\n{}", self.1.run(&["status"]).1);
        let _ = self.0.0.kill();
        println!(
            "--- engine\n{}",
            std::fs::read_to_string(&self.2).unwrap_or_default()
        );
    }
}

/// Cài đặt của một người đã chặn micro của trang [`BLOCKED`].
fn write_preferences(profile: &Path, web: u16) {
    const BLOCK: u8 = 2; // CONTENT_SETTING_BLOCK
    let site = format!("http://{BLOCKED}:{web},*");
    let exceptions = json!({"media_stream_mic": {site: {"setting": BLOCK}}});
    let preferences = json!({"profile": {"content_settings": {"exceptions": exceptions}}});
    let default = profile.join("Default");
    std::fs::create_dir_all(&default).unwrap();
    std::fs::write(default.join("Preferences"), preferences.to_string()).unwrap();
}

/// Chặn micro của trang giả, như người dùng làm trong cài đặt trình duyệt. Chrome bỏ chặn khi kết nối này đóng.
fn block_microphone(profile: &Path, web: u16) -> tungstenite::WebSocket<TcpStream> {
    let active = std::fs::read_to_string(profile.join("DevToolsActivePort")).unwrap();
    let (port, path) = active.trim().split_once('\n').unwrap();
    let address = format!("127.0.0.1:{}", port.trim());
    let stream = TcpStream::connect(&address).unwrap();
    let url = format!("ws://{address}{path}");
    let (mut socket, _) = tungstenite::client(url.as_str(), stream).unwrap();
    let params = json!({"permission": {"name": "microphone"}, "setting": "denied", "origin": format!("http://{HOST}:{web}")});
    let command = json!({"id": 1, "method": "Browser.setPermission", "params": params});
    socket.send(command.to_string().into()).unwrap();
    let reply = socket.read().unwrap().into_text().unwrap();
    assert!(!reply.contains("\"error\""), "{reply}");
    socket
}

fn until(what: &str, seconds: u64, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(seconds);
    while !done() {
        assert!(Instant::now() < end, "chờ quá {seconds} giây: {what}");
        sleep(Duration::from_millis(200));
    }
}

#[test]
#[ignore = "mở trình duyệt thật; CI chạy bằng `pnpm rust:chat-windows`"]
fn a_sentence_goes_through_the_whole_pipeline_in_a_hidden_window() {
    let browser = std::env::var("VOICE_BRIDGE_TEST_BROWSER")
        .expect("đặt VOICE_BRIDGE_TEST_BROWSER là đường dẫn Chrome for Testing");
    let dir = tempfile::tempdir().unwrap();
    let at = |name: &str| dir.path().join(name).display().to_string();
    let (web, port) = (serve(), free_port());
    copy_extension(&dir.path().join("ext"), port);
    write_tone(&dir.path().join("tone.wav"));
    write_preferences(&dir.path().join("profile"), web);

    let socket = if cfg!(windows) {
        format!(r"\\.\pipe\voice-bridge-pipeline-{}", std::process::id())
    } else {
        at("sock")
    };
    let stats = dir.path().join("state").join("turns.jsonl");
    std::fs::create_dir_all(stats.parent().unwrap()).unwrap();
    // Ghi mã ghép cặp như thể engine đã tự mở trang: bài thử mở cửa sổ bằng API để đưa được cờ riêng cho trình duyệt.
    let pages = if cfg!(windows) {
        stats.with_file_name("chat-pages.json")
    } else {
        PathBuf::from(format!("{socket}.pages"))
    };
    let ours = json!({ "window": "", "token": TOKEN });
    let opened = json!({ HOST: ours, BLOCKED: ours });
    std::fs::write(pages, opened.to_string()).unwrap();

    let cli = Cli(vec![
        ("VOICE_BRIDGE_SOCK", socket),
        ("VOICE_BRIDGE_PORT", port.to_string()),
        ("VOICE_BRIDGE_STATS", stats.display().to_string()),
        ("VOICE_BRIDGE_SETTINGS", at("settings.json")),
        ("VOICE_BRIDGE_LOGS", at("logs")),
        ("VOICE_BRIDGE_SITES", String::new()),
        ("VOICE_BRIDGE_TALK_KEY", String::new()),
    ]);
    let log = dir.path().join("engine.log");
    let out = std::fs::File::create(&log).unwrap();
    let serve = cli
        .command(&["serve"])
        .stdin(Stdio::null())
        .stdout(out.try_clone().unwrap())
        .stderr(out)
        .spawn()
        .unwrap();
    let mut engine = Engine(Running(serve), &cli, log, None);
    until("engine trả lời", 20, || cli.run(&["status"]).0);
    let status = || -> Value { serde_json::from_str(&cli.run(&["status"]).1).unwrap_or_default() };

    let desk = desktop::detect();
    let launch = Launch {
        program: browser.into(),
        args: vec![
            format!("--user-data-dir={}", at("profile")),
            format!("--load-extension={}", at("ext")),
            "--no-first-run".into(),
            "--no-default-browser-check".into(),
            "--use-mock-keychain".into(),
            "--remote-debugging-port=0".into(), // trình duyệt ghi cổng nó chọn vào profile
            // Máy CI không có micro, và không ai bấm vào trang để mở khóa âm thanh. Không tự cấp quyền micro: tiện ích phải cấp.
            "--use-fake-device-for-media-stream".into(),
            "--autoplay-policy=no-user-gesture-required".into(),
        ],
    };
    // Mở trình duyệt trước và đợi extension nối tới, rồi mới mở trang: mở cùng lúc thì mã của extension không kịp vào trang.
    let first = Command::new(&launch.program)
        .args(&launch.args)
        .arg("about:blank")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    engine.3 = Some(Running(first));
    until("extension nối tới engine", 60, || {
        status()["extensionConnected"] == true
    });
    let open = |host: &str| {
        let url = format!("http://{host}:{web}/d.html?rec=mr&final=200#voice-bridge={TOKEN}");
        let window = ChatWindow {
            url: &url,
            browser: &launch,
            profile: "Default",
            hidden: true,
            needs_frames: false,
        };
        desk.open_chat(&window).unwrap()
    };
    let window = open(HOST);

    // Trên máy Mac mới, trình duyệt phải từng chạy một lần rồi: lần đầu macOS làm nó đứng hàng phút, xem docs/04.
    until("trang giả nối tới engine", 60, || {
        status()["tab"][HOST]["ready"] == true
    });
    until("tiện ích cho phép micro", 30, || {
        status()["tab"][HOST]["mic"] == "granted"
    });

    let microphone_of = |host: &str| status()["tab"][host]["mic"].clone();
    let microphone = || microphone_of(HOST);
    for turn in 1..=4 {
        if turn == 4 {
            // Người dùng chặn micro lúc trang đang mở: ứng dụng phải thấy ngay, và lượt nói hỏng ngay với đúng lý do. Cho phép lại là chạy.
            let blocked = block_microphone(&dir.path().join("profile"), web);
            until("thấy micro bị chặn", 10, || microphone() == "denied");
            let begun = Instant::now();
            let (ok, _, err) = cli.run(&["file", &at("tone.wav"), HOST]);
            println!("  bị chặn: {err:?} sau {:?}", begun.elapsed());
            assert!(!ok && err.contains("chặn micro"), "{err}");
            drop(blocked);
            until("thấy micro được phép lại", 10, || {
                microphone() == "granted"
            });
        }
        let begun = Instant::now();
        let (ok, text, err) = cli.run(&["file", &at("tone.wav"), HOST]);
        println!("  lượt {turn}: {:?} sau {:?}", text, begun.elapsed());
        assert!(ok && text == SPOKEN, "lượt {turn}: {text:?} {err}");
        // Hỏi hệ thống, không hỏi trang: Dock của macOS bận thì trang tưởng mình còn hiện dù cửa sổ đã ở ngoài màn hình, và ngược lại.
        assert!(
            !native::in_sight(&window),
            "người dùng còn thấy cửa sổ chat"
        );
    }

    // Người dùng đã chặn trong cài đặt thì tiện ích để yên, tới khi chính họ bấm cho phép trong ứng dụng.
    let blocked = open(BLOCKED);
    until("trang bị chặn nối tới", 30, || {
        microphone_of(BLOCKED) == "denied"
    });
    sleep(Duration::from_secs(2));
    assert_eq!(microphone_of(BLOCKED), "denied", "tự bật lại");
    let (ok, _, err) = cli.run(&["unblock", BLOCKED]);
    println!(
        "  bấm cho phép: {ok} {err:?}, micro {}",
        microphone_of(BLOCKED)
    );
    assert!(ok && microphone_of(BLOCKED) == "granted", "{err}");

    desk.close_chat(&blocked).unwrap();
    desk.close_chat(&window).unwrap();
}
