//! vbctl: chạy engine và ra lệnh cho nó. Dùng cho phím tắt, chẩn đoán và kiểm thử.

use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};
use voice_bridge_core::error_code::ErrorCode;
use voice_bridge_engine::Fail;
use voice_bridge_engine::chat_pages::{self, ChatPages, Progress, open_and_wait};
use voice_bridge_engine::client::Client;
use voice_bridge_engine::config::{self, Config};
use voice_bridge_engine::desktop;
use voice_bridge_engine::dictation::{self, Command, Delivery};
use voice_bridge_engine::history::EntryContent;
use voice_bridge_engine::settings;

const HELP: &str = "\
vbctl: nói -> web chat -> chữ.

  vbctl serve                   chạy engine (Ctrl+C để tắt)
  vbctl open <site>...          mở trang trong Chrome (cửa sổ riêng, ẩn đi); trang đã mở thì bỏ qua
  vbctl close [site...]         đóng các cửa sổ đó
  vbctl press | release         nhấn, nhả phím nói (khi phím được gán ngoài ứng dụng): giữ để nói, chạm hai lần để nói rảnh tay
  vbctl toggle                  nói rảnh tay, gọi lần nữa để dừng và chèn chữ
  vbctl finish | again          dừng và chèn chữ; lấy chữ từ câu vừa hủy hoặc vừa hỏng
  vbctl status
  vbctl start [site]            bắt đầu nghe micro
  vbctl stop                    dừng, in chữ ra stdout, số đo ra stderr
  vbctl cancel                  bỏ lượt đang nói
  vbctl retry [site]            phát lại lượt vừa nói (khi trang lỗi, hoặc để thử trang khác)
  vbctl last                    in lại kết quả gần nhất
  vbctl history                 các câu gần đây: mã, bao nhiêu phút trước, còn bản thu không, chữ
  vbctl history retry <mã> [site]   thử lại một câu trong lịch sử
  vbctl stats                   độ trễ các lượt đã nói, theo trang
  vbctl file <audio> [site]     phát file thay cho micro
  vbctl learn <site> [audio]    dạy công thức: bạn tự bấm nút mic trên trang
  vbctl trace <audio> <site>    như file, và ghi diễn biến ô nhập, nút, micro ra màn hình engine
  vbctl inspect <site>          xem trang có nút gì quanh ô nhập
  vbctl forget <site>           quên công thức đã lưu
  vbctl unblock <site>          cho phép micro của trang mà trình duyệt đang chặn
  vbctl insert <chữ>            thử riêng phần chèn chữ

site: chatgpt | gemini | claude | grok. Không ghi site: theo thứ tự Claude, Grok, ChatGPT, Gemini; lỗi thì tự chuyển trang khác.
Biến môi trường: VOICE_BRIDGE_PROFILE (mặc định \"Default\"), VOICE_BRIDGE_BROWSER, VOICE_BRIDGE_VISIBLE=1 để không ẩn cửa sổ.";

type Outcome = Result<(), Box<dyn Error>>;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    if log::set_logger(&Screen).is_ok() {
        log::set_max_level(log::LevelFilter::Trace);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// Nhật ký của engine ra thẳng màn hình, để người dùng nhìn thấy trong tmux.
struct Screen;

impl log::Log for Screen {
    /// Thư viện khác cũng ghi qua `log`, có cái ghi cả nội dung gói tin.
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.target().starts_with("voice_bridge")
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            let mark = match record.level() {
                log::Level::Error | log::Level::Warn => '!',
                log::Level::Info => '·',
                log::Level::Debug | log::Level::Trace => ' ',
            };
            eprintln!("{mark} {}", record.args());
        }
    }

    fn flush(&self) {}
}

async fn run(args: &[&str]) -> Outcome {
    let ask = async |op, site, file| Client::from_env().ask(op, site, file).await;
    match args {
        ["serve"] => Ok(voice_bridge_engine::serve(serve_config()?, interrupted()).await?),
        ["open", sites @ ..] if !sites.is_empty() => open(sites).await,
        ["close", sites @ ..] => close(sites),
        ["stats"] => stats(),
        ["insert", text] => {
            let desktop = desktop::detect();
            let target = desktop.active_window();
            let done = match dictation::insert(&*desktop, text, target.as_ref())? {
                Delivery::Pasted => "đã dán",
                Delivery::CopiedOnly => "nằm ở clipboard",
            };
            desktop.leave_clipboard();
            println!("{done}");
            Ok(())
        }
        ["history"] => history().await,
        ["history", "retry", entry, site @ ..] => {
            let entry = entry.parse().map_err(|_| "mã của câu phải là một số")?;
            let client = Client::from_env();
            let reply = client.retry_entry(entry, site.first().copied()).await;
            print_reply("retry", &reply.map_err(explain)?);
            Ok(())
        }
        [action @ ("press" | "release" | "toggle" | "finish" | "again")] => talk(action).await,
        ["file", file, site @ ..] => show("file", site.first().copied(), Some(file)).await,
        ["trace", file, site] => show("trace", Some(site), Some(file)).await,
        ["learn", site, file @ ..] => show("learn", Some(site), file.first().copied()).await,
        ["key", key, site] => {
            ask("key", Some(site), Some(key)).await?;
            Ok(())
        }
        ["unblock", site] => {
            ask("unblockMicrophone", Some(site), None).await?;
            Ok(())
        }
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

async fn show(op: &str, site: Option<&str>, file: Option<&str>) -> Outcome {
    let file = file
        .map(|f| std::path::absolute(f).map(|p| p.to_string_lossy().into_owned()))
        .transpose()?;
    if let Some(f) = file.as_deref().filter(|f| !Path::new(f).is_file()) {
        return Err(format!("không có file {f}").into());
    }
    let reply = Client::from_env().ask(op, site, file.as_deref()).await;
    print_reply(op, &reply.map_err(explain)?);
    Ok(())
}

fn explain(e: Fail) -> String {
    match e.code {
        ErrorCode::EngineNotRunning => e.to_string(),
        _ => format!("lỗi: {e}"),
    }
}

/// Chữ ra stdout, số đo ra stderr.
fn print_reply(op: &str, reply: &Value) {
    if let Some(text) = reply["text"].as_str() {
        println!("{text}");
    }
    if matches!(op, "inspect" | "forget" | "start") {
        return;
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
}

async fn history() -> Outcome {
    let page = Client::from_env().history(None).await.map_err(explain)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64;
    for entry in &page.entries {
        let minutes = now.saturating_sub(entry.at) / 60_000;
        let audio = entry
            .audio_seconds
            .map_or("-".to_owned(), |s| format!("{s:.1}s"));
        let content = match &entry.content {
            EntryContent::Spoken { text, .. } => text.clone(),
            EntryContent::Failed { code } => format!("[{code}]"),
            EntryContent::Interrupted => "[bỏ dở]".to_owned(),
            EntryContent::Draft { text, host } => format!("[nháp ở {host}] {text}"),
        };
        println!("{}  {minutes}p  {audio}  {content}", entry.id);
    }
    if page.more {
        println!("(còn câu cũ hơn)");
    }
    Ok(())
}

async fn open(sites: &[&str]) -> Outcome {
    let show = |site: &str, progress: Progress| match progress {
        Progress::AlreadyOpen => println!("{site}: đã mở sẵn"),
        Progress::Failed(e) => eprintln!("{site}: {e}"),
        Progress::Ready => println!("{site}: sẵn sàng"),
        Progress::NotReady => println!(
            "{site}: CHƯA dùng được (chưa đăng nhập, có hộp thoại che, hoặc trang không có nút đọc chính tả)"
        ),
    };
    Ok(open_and_wait(&Client::from_env(), &chat_pages(), sites, show).await?)
}

fn close(sites: &[&str]) -> Outcome {
    for host in chat_pages::close(&chat_pages(), sites)? {
        println!("đã đóng {host}");
    }
    Ok(())
}

fn chat_pages() -> ChatPages {
    let config = Config::from_env();
    ChatPages::new(desktop::detect(), &config)
}

/// Phím gọi lệnh này, không ai nhìn thấy màn hình của nó: engine chưa chạy thì phải báo ra chỗ khác.
async fn talk(action: &str) -> Outcome {
    let command = Command::parse(action).ok_or("không có việc này")?;
    let done = Client::from_env().talk(command).await;
    if let Err(e) = &done
        && let Err(quiet) = desktop::detect().notify("Voice bridge", &e.message, 4000)
    {
        log::warn!("không hiện được thông báo: {quiet}");
    }
    Ok(done?)
}

/// Chạy một mình thì không có khung nổi, nên báo bằng thông báo của hệ thống.
fn serve_config() -> std::io::Result<Config> {
    let settings = settings::load(&config::settings_file())?.settings;
    Ok(Config {
        notify: true,
        ..Config::from_env().with_settings(&settings)
    })
}

fn stats() -> Outcome {
    let text = std::fs::read_to_string(config::stats_file()).map_err(|_| "chưa có lượt nào")?;
    print!("{}", stats_table(&text));
    Ok(())
}

/// Cột trong bảng, và tên cũ của nó trong những dòng ghi trước ngày 27/12/2026.
const COLUMNS: [(&str, &str); 7] = [
    ("firstFrame", "thu_dau_tien"),
    ("micOpen", "mo_mic"),
    ("backlog", "ton_dong"),
    ("drain", "xa"),
    ("pageProcessing", "trang_xu_ly"),
    ("settle", "cho_on_dinh"),
    ("total", "tong"),
];

fn stats_table(rows: &str) -> String {
    let either = |v: &Value, (new, old): (&str, &str)| v.get(new).or_else(|| v.get(old)).cloned();
    let mut by_site: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for row in rows
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
    {
        let site = either(&row, ("host", "trang"));
        let site = site.as_ref().and_then(Value::as_str).unwrap_or("?");
        by_site.entry(site.to_owned()).or_default().push(row);
    }
    let head: String = COLUMNS.iter().map(|(c, _)| format!("{c:>15}")).collect();
    let mut table = format!(
        "{:<20}{:>5}{:>5}  {head}   (hụt: số lượt trang hết tiếng để nghe giữa câu; còn lại là ms, trung vị/p95)\n",
        "trang", "lượt", "hụt"
    );
    for (site, rows) in by_site {
        let cells: String = COLUMNS
            .iter()
            .map(|c| {
                let value = |r: &Value| either(&r["ms"], *c)?.as_i64();
                let mut v: Vec<i64> = rows.iter().filter_map(value).collect();
                v.sort_unstable();
                let cell = match v.len() {
                    0 => "-".to_owned(),
                    n => format!("{}/{}", v[n / 2], v[n * 95 / 100]),
                };
                format!("{cell:>15}")
            })
            .collect();
        let torn = rows.iter().filter(|r| r["gaps"].as_u64() > Some(0));
        table += &format!("{site:<20}{:>5}{:>5}  {cells}\n", rows.len(), torn.count());
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Người dùng có sẵn hàng trăm dòng ghi bằng tên cũ. Extension bản cũ cũng còn gửi vài tên cũ.
    #[test]
    fn stats_from_before_the_renaming_still_count() {
        let rows = r#"
            {"trang":"claude.ai","ms":{"tong":500,"mo_mic":180,"trang_xu_ly":280}}
            {"host":"claude.ai","gaps":2,"ms":{"total":700,"micOpen":200,"pageProcessing":300}}
            {"host":"claude.ai","ms":{"total":600,"micOpen":null,"trang_xu_ly":290}}
            không phải JSON"#;
        let table = stats_table(rows);
        let line = table.lines().nth(1).unwrap();
        let cells: Vec<&str> = line.split_whitespace().collect();
        let dash = "-";
        assert_eq!(
            cells,
            [
                "claude.ai",
                "3",
                "1",
                dash,
                "200/200",
                dash,
                dash,
                "290/300",
                dash,
                "600/700"
            ]
        );
        assert_eq!(table.lines().count(), 2);
    }
}
