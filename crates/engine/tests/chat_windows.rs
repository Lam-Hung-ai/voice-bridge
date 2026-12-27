//! Cửa sổ chat với trình duyệt thật, trên máy Windows và macOS của CI: `pnpm rust:chat-windows`. Linux có `cargo e2e opening`.
//!
//! Trang giả gửi về mỗi 100 ms: nó đang hiện hay ẩn.
#![cfg(any(windows, target_os = "macos"))]
#![allow(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "bài thử: hỏng thì panic là đúng; số đo để đọc trên CI"
)]

use serde_json::Value;
use std::fmt::Debug;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};
use voice_bridge_engine::browsers::{self, Browser, Launch};
use voice_bridge_engine::desktop::{self, ChatWindow, Desktop, DesktopError};
use voice_bridge_native::chat_windows as native;

const PAGE: &str = "<!doctype html><title>chat</title><script>
new EventSource('/ticks').onmessage=()=>fetch('/told',{method:'POST',body:JSON.stringify({page:location.hostname,seen:document.visibilityState})});
</script>";

struct Print;

impl log::Log for Print {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }
    fn log(&self, line: &log::Record<'_>) {
        println!("    [{}] {}", line.level(), line.args());
    }
    fn flush(&self) {}
}

type Told = Arc<Mutex<Vec<(Instant, Value)>>>;

/// Trả về cổng, và những gì các trang đã báo.
fn serve() -> (u16, Told) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let told = Told::default();
    let all = Arc::clone(&told);
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let told = Arc::clone(&all);
            thread::spawn(move || answer(stream, &told)); // trình duyệt bỏ ngang kết nối là chuyện thường
        }
    });
    (port, told)
}

fn answer(mut stream: TcpStream, told: &Told) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let (mut line, mut length) = (String::new(), 0);
    reader.read_line(&mut line)?;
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
    if line.starts_with("POST") {
        let mut body = vec![0; length];
        reader.read_exact(&mut body)?;
        if let Ok(news) = serde_json::from_slice(&body) {
            told.lock().unwrap().push((Instant::now(), news));
        }
        return stream.write_all(b"HTTP/1.1 204 OK\r\nConnection: close\r\n\r\n");
    }
    if line.contains("/ticks") {
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n")?;
        loop {
            stream.write_all(b"data: 1\n\n")?;
            sleep(Duration::from_millis(100));
        }
    }
    let head =
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\n";
    stream.write_all(format!("{head}{PAGE}").as_bytes())
}

fn until(what: &str, seconds: u64, mut done: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(seconds);
    while !done() {
        assert!(Instant::now() < end, "chờ quá {seconds} giây: {what}");
        sleep(Duration::from_millis(20));
    }
}

/// Tin mới nhất của một trang, không quá cũ: trang đứng thì không có tin mới.
fn latest(told: &Told, page: &str) -> Option<Value> {
    let told = told.lock().unwrap();
    let mut recent = told.iter().rev();
    let (at, news) = recent.find(|(_, news)| news["page"] == page)?;
    (at.elapsed() < Duration::from_secs(1)).then(|| news.clone())
}

/// Cửa sổ thật sự ẩn, mà trang vẫn trả lời tin từ server đều đặn: đó là nhịp duy nhất mà `ext/page.js` dựa vào.
fn hidden_but_alive(told: &Told, page: &str) {
    until(&format!("{page} trả lời"), 15, || {
        latest(told, page).is_some()
    });
    sleep(Duration::from_secs(3)); // cho trình duyệt đủ lúc để giành lại con trỏ, và coi cửa sổ là bị che
    let begun = Instant::now();
    sleep(Duration::from_secs(2));
    let told = told.lock().unwrap();
    let since = |(at, news): &&(Instant, Value)| *at >= begun && news["page"] == page;
    let news: Vec<_> = told.iter().filter(since).collect();
    let gaps = news.windows(2).map(|pair| pair[1].0 - pair[0].0);
    let (count, slowest) = (news.len(), gaps.max().unwrap_or_default());
    let state = news.last().map(|(_, news)| news["seen"].clone());
    println!("  {page}: {count} tin trong 2 giây, chậm nhất {slowest:?}, {state:?}");
    // Máy macOS của CI chậm hơn nhịp gửi. Điều phải bắt là trang đứng hàng giây.
    assert!(count >= 8 && slowest < Duration::from_millis(600));
    assert_eq!(state, Some(Value::from("hidden")), "người dùng còn thấy nó");
}

fn visible(told: &Told, page: &str) {
    until(&format!("{page} hiện ra"), 10, || {
        latest(told, page).is_some_and(|news| news["seen"] == "visible")
    });
}

/// Người dùng đang gõ ở một ứng dụng khác.
fn someone_is_writing() {
    if cfg!(windows) {
        run(Command::new("notepad.exe"));
        sleep(Duration::from_secs(3));
        // Cửa sổ do tiến trình chạy ngầm mở thì Windows không tự đưa ra trước.
        let mut focus = Command::new("powershell");
        focus.args(["-NoProfile", "-Command"]);
        focus.arg("(New-Object -ComObject WScript.Shell).AppActivate('Notepad')");
        let focused = focus.output().unwrap();
        println!(
            "Notepad ra trước: {}",
            String::from_utf8_lossy(&focused.stdout).trim()
        );
    } else {
        let note = std::env::temp_dir().join("voice-bridge-note.txt");
        std::fs::write(&note, "đang gõ").unwrap();
        let opened = Command::new("open")
            .args(["-a", "TextEdit"])
            .arg(note)
            .status();
        assert!(opened.unwrap().success());
    }
    sleep(Duration::from_secs(4));
}

fn run(mut program: Command) {
    let mut running = program.spawn().unwrap();
    thread::spawn(move || running.wait());
}

/// Con trỏ rời ứng dụng người dùng đang gõ bao lâu, trong lúc làm `work`.
///
/// macOS chỉ cho biết ứng dụng, nên không thấy được việc nhảy giữa hai cửa sổ của cùng một trình duyệt.
fn away_while<T: Debug>(desk: &Arc<dyn Desktop>, work: impl FnOnce() -> T) -> (T, Duration) {
    let user = desk.active_window().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let watch = {
        let (desk, user, stop) = (Arc::clone(desk), user.clone(), Arc::clone(&stop));
        thread::spawn(move || {
            let (mut away, mut last) = (Duration::ZERO, Instant::now());
            while !stop.load(Ordering::Relaxed) {
                let elsewhere = desk.active_window().as_deref() != Some(&*user);
                let now = Instant::now();
                away += if elsewhere {
                    now - last
                } else {
                    Duration::ZERO
                };
                last = now;
                sleep(Duration::from_millis(1));
            }
            away
        })
    };
    let done = work();
    let end = Instant::now() + Duration::from_secs(3);
    while desk.active_window().as_ref() != Some(&user) {
        let now = desk.active_window();
        assert!(
            Instant::now() < end,
            "con trỏ ở {now:?}, không về {user}; {done:?}; {:?}",
            native::list(Path::new(""))
        );
        sleep(Duration::from_millis(20));
    }
    stop.store(true, Ordering::Relaxed);
    (done, watch.join().unwrap())
}

#[test]
#[ignore = "mở trình duyệt thật; CI chạy bằng `pnpm rust:chat-windows`"]
fn a_chat_page_lives_in_the_background() {
    log::set_logger(&Print).unwrap();
    log::set_max_level(log::LevelFilter::Info);
    assert!(native::ready(), "máy này chưa cho quyền Trợ năng");
    let desk: Arc<dyn Desktop> = desktop::detect();
    let browsers = browsers::installed();
    assert!(!browsers.is_empty(), "không tìm thấy trình duyệt nào");
    let (port, told) = serve();
    for browser in &browsers {
        someone_is_writing();
        println!("== {:?} ({})", browser.id, browser.program.display());
        try_browser(&desk, browser, port, &told);
    }
}

fn try_browser(desk: &Arc<dyn Desktop>, browser: &Browser, port: u16, told: &Told) {
    let data = tempfile::tempdir().unwrap();
    let mut launch = Launch::from(browser);
    launch.args = [
        format!("--user-data-dir={}", data.path().display()),
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
        "--use-mock-keychain".into(),
    ]
    .into();
    let name = format!("{:?}", browser.id).to_lowercase();
    let open = |page: &str| {
        let url = format!("http://{page}:{port}/new#webstt=ma");
        let (opened, away) = away_while(desk, || {
            desk.open_chat(&ChatWindow {
                url: &url,
                browser: &launch,
                profile: "Default",
                hidden: true,
                needs_frames: false,
            })
        });
        println!("  mở {page}: con trỏ rời ô đang gõ {} ms", away.as_millis());
        opened.unwrap()
    };

    let page = |n: &str| format!("{n}.{name}.localhost");
    let (first, second, third) = (page("a"), page("b"), page("c"));
    let writing = desk.active_window();
    // Trình duyệt đang tắt, và hai trang mở liền nhau, như lúc ứng dụng khởi động.
    let (a, b) = (open(&first), open(&second));
    hidden_but_alive(told, &first);
    hidden_but_alive(told, &second);
    assert_eq!(desk.active_window(), writing, "con trỏ lại bị giành mất");
    let theirs = open_their_own_window(&launch);
    let c = open(&third); // trình duyệt đang chạy, có cửa sổ của người dùng
    hidden_but_alive(told, &third);
    for window in [&a, &b, &c] {
        assert!(desk.is_open(window));
    }
    assert!(a != b && b != c);

    let pressed = desk.press_key(&b, "space");
    assert!(matches!(pressed, Err(DesktopError::Unsupported)));
    let user = desk.active_window();

    desk.show_chat(&a).unwrap();
    visible(told, &first);
    if cfg!(windows) {
        until("trang được đưa ra trước", 3, || {
            desk.active_window() != user
        });
    }
    hidden_but_alive(told, &second);
    desk.hide_chat(&a, false).unwrap();
    hidden_but_alive(told, &first);

    for window in [&a, &b, &c] {
        desk.close_chat(window).unwrap();
        until("cửa sổ đóng hẳn", 5, || !desk.is_open(window));
    }
    assert!(
        desk.close_chat(&a).is_err(),
        "cửa sổ đã đóng thì không đóng gì nữa"
    );
    assert!(native::exists(&theirs), "không đụng cửa sổ của người dùng");
    assert!(native::close(&theirs));
    until("trình duyệt đóng hết cửa sổ", 5, || {
        !native::exists(&theirs)
    });
}

/// Cửa sổ duyệt web bình thường, trong cùng trình duyệt và profile.
fn open_their_own_window(launch: &Launch) -> String {
    let program: &Path = &launch.program;
    let before = native::list(program);
    let mut browser = Command::new(program);
    browser.args(&launch.args).arg("about:blank");
    run(browser);
    let mut found = None;
    until("cửa sổ của người dùng", 15, || {
        let mut now = native::list(program).into_iter();
        found = now.find(|w| before.iter().all(|b| b.id != w.id));
        found.is_some()
    });
    sleep(Duration::from_secs(2));
    found.unwrap().id
}
