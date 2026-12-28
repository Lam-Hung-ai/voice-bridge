//! Kiểm thử cả đường ống bằng trình duyệt và PipeWire thật, trên trang chat giả. Xem docs/02, mục 10.

mod env;
mod groups;
mod history;
mod keys;
mod latency;
mod nested;
mod opening;
mod paste;
mod pointer;
mod site;
mod speech;

use env::{Env, Options, Place, Shared};
use groups::{GROUPS, Group};
use std::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::Poll;
use std::time::{Duration, Instant};
use std::{fs, thread};
use tokio::signal::unix::{SignalKind, signal};

pub type Res<T = ()> = Result<T, Box<dyn Error + Send + Sync>>;

const HELP: &str = "\
Kiểm thử cả đường ống. Mỗi nhóm có PipeWire, màn hình ảo, trình duyệt, engine riêng, nên không đụng máy thật.

  cargo e2e [--jobs N] [--app | --exe TỆP] [--src THƯ_MỤC] [nhóm...]

  --jobs N    chạy cùng lúc bao nhiêu nhóm. Nhiều quá thì máy quá tải và tiếng bị đứt
  --app       engine chạy trong ứng dụng desktop thay cho `vbctl serve`; cần `pnpm build` trước
  --exe TỆP   thử chương trình khác có cùng lệnh, ví dụ bản Python dự phòng: --exe voice_bridge.py
  --src DIR   thử một bản mã khác, để so với bản hiện tại
  tên@N       chạy nhóm đó với VOICE_BRIDGE_TAIL=N
";

/// Mỗi nhóm một bộ cổng riêng, và chỉ có chừng ấy bộ: hai bên so với nhau thì vẫn phải vừa dải cổng ở `env.rs`.
const MOST_RUNS: usize = 30;
const _: () = assert!(GROUPS.len() <= MOST_RUNS, "thêm nhóm thì phải thêm cổng");

pub fn pause(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Đang thử bản nào.
pub struct Suite {
    pub root: PathBuf,
    pub src: PathBuf,
    pub exe: PathBuf,
    /// Lệnh để bật engine: `vbctl serve`, hoặc ứng dụng desktop.
    pub engine: Vec<String>,
    /// Bản mã khác, chỉ để so.
    pub old: bool,
    /// Engine chạy trong ứng dụng desktop, nên có khung nổi.
    pub in_app: bool,
}

impl Suite {
    /// Bản Python dự phòng: có vài lỗi đã biết mà chỉ bản Rust sửa.
    pub fn python(&self) -> bool {
        self.exe.extension().is_some_and(|e| e == "py")
    }
}

struct Plan {
    suite: Suite,
    jobs: usize,
    first_slot: u16,
    runs: Vec<(String, &'static Group, Option<String>)>,
}

fn plan() -> Res<Option<Plan>> {
    let root = fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))?;
    let (mut src, mut exe, mut jobs) = (None, None, None);
    let mut in_app = false;
    let mut names = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} cần một giá trị"));
        match arg.as_str() {
            "--src" => src = Some(fs::canonicalize(value()?)?),
            "--exe" => exe = Some(fs::canonicalize(value()?)?),
            "--app" => in_app = true,
            "--jobs" => jobs = Some(value()?.parse::<usize>()?.max(1)),
            "-h" | "--help" => return Ok(None),
            _ => names.push(arg),
        }
    }
    let old = src.is_some();
    let src = src.unwrap_or_else(|| root.clone());
    let exe = match exe {
        Some(exe) => exe,
        None => {
            // Luôn thử đúng mã hiện tại, không thử nhầm bản dựng cũ.
            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
            let mut build = Command::new(cargo);
            build.args(["build", "--release", "--locked", "-q"]);
            build.args(["-p", "voice-bridge-engine"]);
            if in_app {
                build.args(["-p", "voice-bridge", "--features", "tauri/custom-protocol"]);
            }
            if !build.current_dir(&src).status()?.success() {
                return Err("không dựng được chương trình cần thử".into());
            }
            src.join("target/release/vbctl")
        }
    };
    let engine = if in_app {
        let app = exe.with_file_name("voice-bridge");
        vec![app.display().to_string(), "--hidden".into()]
    } else {
        vec![exe.display().to_string(), "serve".into()]
    };
    if names.is_empty() {
        let default = GROUPS.iter().filter(|g| g.place == Place::Virtual);
        names = default.map(|g| g.name.to_owned()).collect();
        names.reverse(); // nhóm dài nằm cuối danh sách: chạy trước thì cả bộ xong sớm hơn
    }
    let mut runs = Vec::new();
    for name in names {
        let (base, tail) = match name.split_once('@') {
            Some((base, tail)) => (base, Some(tail.to_owned())),
            None => (name.as_str(), None),
        };
        let group = GROUPS.iter().find(|g| g.name == base).ok_or_else(|| {
            let known: Vec<&str> = GROUPS.iter().map(|g| g.name).collect();
            format!("không có nhóm {base}; đang có: {}", known.join(" "))
        })?;
        runs.push((name, group, tail));
    }
    if runs.len() > MOST_RUNS {
        return Err(format!("mỗi lần chạy nhiều nhất {MOST_RUNS} nhóm").into());
    }
    let cores = thread::available_parallelism().map_or(4, usize::from);
    Ok(Some(Plan {
        jobs: jobs.unwrap_or((cores * 2 / 3).max(1)), // chạy nhiều hơn thì từ bị đứt đôi dễ gặp hơn, xem docs/07
        // Cổng khác nhau, để so hai bản mã cùng lúc được.
        first_slot: if old { MOST_RUNS as u16 } else { 0 },
        suite: Suite {
            root,
            src,
            exe,
            engine,
            old,
            in_app,
        },
        runs,
    }))
}

/// Chạy một nhóm; trả về số lỗi.
fn run(plan: &Plan, i: usize, live: &Mutex<Vec<Arc<Shared>>>) -> usize {
    let (name, group, tail) = &plan.runs[i];
    let begun = Instant::now();
    let mut shared = None;
    let pages: Vec<String> = group.pages.iter().map(|p| (*p).to_owned()).collect();
    let options = Options {
        slot: plan.first_slot + i as u16,
        pages: &pages,
        autoplay: group.autoplay,
        from_store: group.from_store,
        tail: tail.as_deref(),
        place: group.place,
    };
    let result = Env::start(&plan.suite, &options, |s| {
        lock(live).push(Arc::clone(s));
        shared = Some(Arc::clone(s));
    })
    .and_then(|mut env| (group.test)(&mut env, group));
    // Tới đây `Env` đã tự dọn, nhưng nhật ký được giữ lại lúc dừng.
    let mut lines = Vec::new();
    let mut bad = 0;
    if let Some(s) = &shared {
        lines.append(&mut lock(&s.out));
        bad = s.bad.load(Ordering::Relaxed);
        lock(live).retain(|l| !Arc::ptr_eq(l, s));
    }
    if let Err(e) = result {
        bad += 1;
        lines.push(format!("  HỎNG nhóm: {}", env::head(&e.to_string(), 900)));
    }
    if bad > 0
        && let Some(s) = &shared
    {
        let log = lock(&s.engine_log);
        let skip = log.lines().count().saturating_sub(25);
        lines.extend(log.lines().skip(skip).map(|l| format!("    {l}")));
    }
    println!(
        "== {name} ({:.0} giây)\n{}",
        begun.elapsed().as_secs_f64(),
        lines.join("\n")
    );
    bad
}

/// Bị ngắt (Ctrl+C, `kill`, đóng terminal): in phần đã có, tắt mọi tiến trình thử, xóa thư mục tạm.
fn clean_up_when_interrupted(live: Arc<Mutex<Vec<Arc<Shared>>>>) -> Res {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()?;
    let mut signals = {
        let _inside = runtime.enter();
        [
            signal(SignalKind::interrupt())?,
            signal(SignalKind::terminate())?,
            signal(SignalKind::hangup())?,
        ]
    };
    thread::spawn(move || {
        runtime.block_on(std::future::poll_fn(|cx| {
            let any = signals.iter_mut().any(|s| s.poll_recv(cx).is_ready());
            if any { Poll::Ready(()) } else { Poll::Pending }
        }));
        for s in lock(&live).iter() {
            // Terminal có thể đã đóng: không in được thì vẫn phải dọn.
            let mut screen = std::io::stdout();
            let _ = writeln!(screen, "{}", lock(&s.out).join("\n"));
            let _ = writeln!(screen, "{}", env::tail(&s.log_of("daemon"), 1500));
            s.stop();
            s.remove_files();
        }
        std::process::exit(130);
    });
    Ok(())
}

fn all() -> Res<bool> {
    let Some(plan) = plan()? else {
        println!("{HELP}\nNhóm (có dấu * thì phải gọi riêng):");
        for g in &GROUPS {
            println!(
                "  {}{:<9} {}",
                if g.place == Place::Virtual { " " } else { "*" },
                g.name,
                g.about
            );
        }
        return Ok(true);
    };
    let live = Arc::default();
    clean_up_when_interrupted(Arc::clone(&live))?;
    let (next, bad) = (AtomicUsize::new(0), AtomicUsize::new(0));
    thread::scope(|scope| {
        for _ in 0..plan.jobs.min(plan.runs.len()) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= plan.runs.len() {
                        return;
                    }
                    bad.fetch_add(run(&plan, i, &live), Ordering::Relaxed);
                }
            });
            pause(300);
        }
    });
    let bad = bad.into_inner();
    println!(
        "KẾT QUẢ: {}",
        if bad == 0 {
            "tất cả đạt".to_owned()
        } else {
            format!("{bad} lỗi")
        }
    );
    Ok(bad == 0)
}

fn main() -> ExitCode {
    match all() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
