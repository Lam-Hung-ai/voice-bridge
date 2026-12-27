//! vbctl: chạy engine và ra lệnh cho nó. Dùng cho phím tắt, chẩn đoán và kiểm thử.

use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};
use tokio::time::sleep;
use voice_bridge_engine::client::{ClientError, call};
use voice_bridge_engine::config::{self, Config};
use voice_bridge_engine::desktop::{self, ChatWindow, UserDesktop};

const HELP: &str = "\
vbctl: nói -> web chat -> chữ.

  vbctl serve                   chạy engine (Ctrl+C để tắt)
  vbctl open <site>...          mở trang trong Chrome (cửa sổ riêng, ẩn đi); trang đã mở thì bỏ qua
  vbctl close [site...]         đóng các cửa sổ đó
  vbctl press | release         giữ phím để nói, nhả phím thì chèn chữ vào con trỏ (dành cho phím tắt)
  vbctl toggle                  như trên, nhấn một lần để bắt đầu, lần nữa để chèn
  vbctl status
  vbctl start [site]            bắt đầu nghe micro
  vbctl stop                    dừng, in chữ ra stdout, số đo ra stderr
  vbctl cancel                  bỏ lượt đang nói
  vbctl retry [site]            phát lại lượt vừa nói (khi trang lỗi, hoặc để thử trang khác)
  vbctl last                    in lại kết quả gần nhất
  vbctl stats                   độ trễ các lượt đã nói, theo trang
  vbctl file <audio> [site]     phát file thay cho micro
  vbctl learn <site> [audio]    dạy công thức: bạn tự bấm nút mic trên trang
  vbctl trace <audio> <site>    như file, và ghi diễn biến ô nhập, nút, micro ra màn hình engine
  vbctl inspect <site>          xem trang có nút gì quanh ô nhập
  vbctl forget <site>           quên công thức đã lưu
  vbctl insert <chữ>            thử riêng phần chèn chữ

site: chatgpt | gemini | claude | grok. Không ghi site: theo thứ tự Claude, Grok, ChatGPT, Gemini; lỗi thì tự chuyển trang khác.
Biến môi trường: WEBSTT_PROFILE (mặc định \"Default\"), WEBSTT_BROWSER, WEBSTT_VISIBLE=1 để không ẩn cửa sổ.";

const URLS: [(&str, &str); 4] = [
    ("chatgpt", "https://chatgpt.com/"),
    ("gemini", "https://gemini.google.com/app"),
    ("claude", "https://claude.ai/new"),
    ("grok", "https://grok.com/"),
];
/// Trang chỉ mở micro khi cửa sổ thật sự được vẽ.
const NEEDS_FRAMES: &str = "gemini.google.com";
const NOT_RUNNING: &str = "engine chưa chạy: vbctl serve";

type Outcome = Result<(), String>;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

async fn run(args: &[&str]) -> Outcome {
    match args {
        ["serve"] => voice_bridge_engine::serve(Config::from_env(), interrupted())
            .await
            .map_err(|e| e.to_string()),
        ["open", sites @ ..] if !sites.is_empty() => open(sites).await,
        ["close", sites @ ..] => close(sites),
        ["stats"] => stats(),
        ["insert", text] => {
            let desktop = desktop::detect();
            let target = desktop.active_window();
            println!(
                "{}",
                if insert(&*desktop, text, target)? {
                    "đã dán"
                } else {
                    "nằm ở clipboard"
                }
            );
            Ok(())
        }
        ["press", site @ ..] => press(site.first().copied()).await,
        ["release"] => release().await,
        ["toggle", site @ ..] => {
            if ask("status", None, None).await?["dang_thu"] == true {
                release().await
            } else {
                press(site.first().copied()).await
            }
        }
        ["file", file, site @ ..] => show("file", site.first().copied(), Some(file)).await,
        ["trace", file, site] => show("trace", Some(site), Some(file)).await,
        ["learn", site, file @ ..] => show("learn", Some(site), file.first().copied()).await,
        ["key", key, site] => ask("key", Some(site), Some(key)).await.map(drop),
        [op @ ("inspect" | "forget"), site] => show(op, Some(site), None).await,
        [op @ ("start" | "retry"), site @ ..] => show(op, site.first().copied(), None).await,
        [op @ ("status" | "stop" | "cancel" | "last")] => show(op, None, None).await,
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}

async fn interrupted() {
    let ctrl_c = tokio::signal::ctrl_c();
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            tokio::select! { _ = ctrl_c => {}, _ = term.recv() => {} }
            return;
        }
    }
    let _ = ctrl_c.await;
}

/// Gửi một lệnh. Engine trả lỗi thì thành `Err` với đúng câu đó.
async fn ask(op: &str, site: Option<&str>, file: Option<&str>) -> Result<Value, String> {
    let request = json!({"op": op, "site": site, "file": file});
    let reply = call(&config::endpoint(), &request)
        .await
        .map_err(|e| match e {
            ClientError::NotRunning(_) => NOT_RUNNING.to_owned(),
            _ => "engine đã tắt giữa chừng".to_owned(),
        })?;
    match reply["type"].as_str() {
        Some("error") => Err(reply["error"].as_str().unwrap_or("lỗi").to_owned()),
        _ => Ok(reply),
    }
}

async fn show(op: &str, site: Option<&str>, file: Option<&str>) -> Outcome {
    let file = file
        .map(|f| std::path::absolute(f).map(|p| p.to_string_lossy().into_owned()))
        .transpose()
        .map_err(|e| e.to_string())?;
    if let Some(f) = file.as_deref().filter(|f| !Path::new(f).is_file()) {
        return Err(format!("không có file {f}"));
    }
    let reply = ask(op, site, file.as_deref()).await.map_err(|e| {
        if e == NOT_RUNNING {
            e
        } else {
            format!("lỗi: {e}")
        }
    })?;
    if let Some(text) = reply["text"].as_str() {
        println!("{text}");
    }
    if matches!(op, "inspect" | "forget" | "start") {
        return Ok(());
    }
    let details: Map<String, Value> = reply
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(k, v)| {
            !matches!(k.as_str(), "type" | "text")
                && !v.is_null()
                && **v != json!([])
                && **v != json!({})
        })
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let details = Value::Object(details);
    if op == "status" {
        println!("{details}");
    } else {
        eprintln!("{details}");
    }
    Ok(())
}

// ---------- cửa sổ ----------

fn windows() -> BTreeMap<String, String> {
    std::fs::read(Config::from_env().windows_file())
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save(windows: &BTreeMap<String, String>) -> Outcome {
    let text = serde_json::to_string(windows).map_err(|e| e.to_string())?;
    std::fs::write(Config::from_env().windows_file(), text).map_err(|e| e.to_string())
}

/// Chỉ bốn trang đã biết, và trang mô phỏng trên chính máy này khi thử.
fn url_of(site: &str) -> Result<&str, String> {
    let known = URLS.iter().find(|(name, _)| *name == site);
    known
        .map(|(_, url)| *url)
        .or_else(|| is_test_page(site).then_some(site))
        .ok_or_else(|| format!("không biết trang {site}"))
}

/// `http://<tên>.localhost:<cổng>/<đường dẫn>`, giống `url_of` trong `webstt.py`.
fn is_test_page(url: &str) -> bool {
    let parts = || {
        let (authority, path) = url.strip_prefix("http://")?.split_once('/')?;
        let (host, port) = authority.split_once(':')?;
        Some((host.strip_suffix(".localhost")?, port, path))
    };
    let only = |s: &str, extra: &str| {
        s.chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
    };
    parts().is_some_and(|(name, port, path)| {
        !name.is_empty() && only(name, "-") && port.parse::<u16>().is_ok() && only(path, "_.?=&-")
    })
}

fn host_in(url: &str) -> &str {
    let rest = url.split("://").nth(1).unwrap_or(url);
    rest.split(['/', ':', '#']).next().unwrap_or(rest)
}

async fn open(sites: &[&str]) -> Outcome {
    let up = ask("status", None, None).await?;
    let desktop = desktop::detect();
    let (browser, profile) = config::browser();
    let hidden = !config::keep_visible();
    let mut known = windows();
    let mut hosts = Vec::new();
    for site in sites {
        let url = url_of(site)?;
        let host = host_in(url);
        hosts.push((*site, host));
        let needs_frames = host == NEEDS_FRAMES;
        if !up["tab"][host].is_null() {
            println!("{site}: đã mở sẵn");
            if let Some(w) = known.get(host).filter(|_| hidden && needs_frames) {
                desktop.hide_chat(w, true).map_err(|e| e.to_string())?;
            }
            continue;
        }
        let chat = ChatWindow {
            url: &format!("{url}#webstt"),
            browser: browser.as_deref(),
            profile: &profile,
            hidden,
            needs_frames,
        };
        match desktop.open_chat(&chat) {
            Ok(w) => {
                known.insert(host.to_owned(), w);
                save(&known)?;
            }
            Err(e) => eprintln!("{site}: {e}"),
        }
    }
    // Báo ngay trang nào chưa dùng được, đừng để tới lúc nói mới biết.
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let status = ask("status", None, None).await?;
        let ok = |host: &str| status["tab"][host]["start"].is_string();
        if hosts.iter().all(|(_, h)| ok(h)) || Instant::now() > end {
            for (site, host) in &hosts {
                println!(
                    "{site}: {}",
                    if ok(host) {
                        "sẵn sàng"
                    } else {
                        "CHƯA dùng được (chưa đăng nhập, có hộp thoại che, hoặc trang không có nút đọc chính tả)"
                    }
                );
            }
            return Ok(());
        }
        sleep(Duration::from_millis(300)).await;
    }
}

fn close(sites: &[&str]) -> Outcome {
    let desktop = desktop::detect();
    let mut known = windows();
    let hosts: Vec<String> = if sites.is_empty() {
        known.keys().cloned().collect()
    } else {
        sites
            .iter()
            .map(|s| url_of(s).map(|u| host_in(u).to_owned()))
            .collect::<Result<_, _>>()?
    };
    for host in hosts {
        if let Some(window) = known.remove(&host) {
            desktop.close_chat(&window).map_err(|e| e.to_string())?;
            println!("đã đóng {host}");
        }
    }
    save(&known)?;
    if !known.contains_key(NEEDS_FRAMES) {
        desktop.release_hidden().map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ---------- phím tắt và chèn chữ ----------

/// Thông báo chỉ để người dùng biết; không hiện được cũng không làm hỏng lượt nói.
fn tell(desktop: &dyn UserDesktop, title: &str, body: &str, millis: u32) {
    if let Err(e) = desktop.notify(title, body, millis) {
        eprintln!("không hiện được thông báo: {e}");
    }
}

/// `false`: người dùng đã sang cửa sổ khác nên không dán bừa, chữ nằm ở clipboard.
fn insert(desktop: &dyn UserDesktop, text: &str, target: Option<String>) -> Result<bool, String> {
    let same = desktop.active_window() == target;
    let done = if same {
        desktop.paste(text)
    } else {
        desktop.copy(text)
    };
    done.map(|()| same).map_err(|e| e.to_string())
}

async fn press(site: Option<&str>) -> Outcome {
    let desktop = desktop::detect();
    match ask("start", site, None).await {
        Ok(_) => tell(&*desktop, "● Đang nghe", "", 0),
        Err(e) => {
            tell(&*desktop, "webstt", &e, 4000);
            return Err(e);
        }
    }
    Ok(())
}

async fn release() -> Outcome {
    let desktop = desktop::detect();
    let target = desktop.active_window();
    let r = match ask("stop", None, None).await {
        Ok(r) => r,
        Err(e) => {
            if e.contains("không có tiếng nói") || e.contains("chưa bắt đầu") {
                desktop.dismiss_notification().map_err(|e| e.to_string())?;
            } else {
                let body = format!("{e}\nChạy `vbctl retry` để thử lại, không phải nói lại.");
                tell(&*desktop, "Chưa ra chữ", &body, 8000);
            }
            return Err(e);
        }
    };
    let text = r["text"].as_str().unwrap_or_default();
    if !insert(&*desktop, &format!("{text}{}", config::suffix()), target)? {
        tell(
            &*desktop,
            "Cửa sổ đã đổi",
            "Chữ đang ở clipboard, dán bằng Super+V.",
            5000,
        );
    } else if r["nghi_thieu"] == true {
        tell(
            &*desktop,
            "Có thể thiếu chữ",
            "Trang trả về ít chữ hơn bình thường.",
            5000,
        );
    } else {
        desktop.dismiss_notification().map_err(|e| e.to_string())?;
    }
    println!("{text}");
    Ok(())
}

fn stats() -> Outcome {
    const COLUMNS: [&str; 7] = [
        "thu_dau_tien",
        "mo_mic",
        "ton_dong",
        "xa",
        "trang_xu_ly",
        "cho_on_dinh",
        "tong",
    ];
    let text = std::fs::read_to_string(config::stats_file()).map_err(|_| "chưa có lượt nào")?;
    let mut by_site: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for row in text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let site = row["trang"].as_str().unwrap_or("?").to_owned();
        by_site.entry(site).or_default().push(row);
    }
    let head: String = COLUMNS.iter().map(|c| format!("{c:>15}")).collect();
    println!("{:<20}{:>5}  {head}   (ms, trung vị/p95)", "trang", "lượt");
    for (site, rows) in by_site {
        let cells: String = COLUMNS
            .iter()
            .map(|c| {
                let mut v: Vec<i64> = rows.iter().filter_map(|r| r["ms"][c].as_i64()).collect();
                v.sort_unstable();
                let cell = match v.len() {
                    0 => "-".to_owned(),
                    n => format!("{}/{}", v[n / 2], v[n * 95 / 100]),
                };
                format!("{cell:>15}")
            })
            .collect();
        println!("{site:<20}{:>5}  {cells}", rows.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_known_sites_and_local_test_pages_can_be_opened() {
        assert_eq!(url_of("claude"), Ok("https://claude.ai/new"));
        assert!(url_of("http://ws.localhost:8842/d.html?rec=ws&conn=150").is_ok());
        for bad in [
            "http://evil.com/",
            "https://claude.ai.evil.com/",
            "http://evil.com/.localhost:1/",
            "http://ws.localhost.evil.com:1/",
            "http://user@ws.localhost:1/",
            "http://.localhost:1/",
            "http://ws.localhost/",
            "--app=x",
        ] {
            assert!(url_of(bad).is_err(), "{bad}");
        }
    }
}
