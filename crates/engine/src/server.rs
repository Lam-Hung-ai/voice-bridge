//! Hai cửa vào của engine: WebSocket cho extension, và socket nội bộ cho dòng lệnh và giao diện.

use crate::Object;
use crate::client::{MAX_LINE, name};
use crate::config::{self, Config, beside};
use crate::desktop::{self, Desktop, UserDesktop};
use crate::dictation::{Command, Dictation};
use crate::engine::{CHECK_STALE, Engine};
use crate::notifier;
use crate::settings;
use crate::turn::{Fail, object};
use futures_util::{SinkExt, StreamExt};
use interprocess::local_socket::ListenerOptions;
use interprocess::local_socket::tokio::{Listener, Stream, prelude::*};
use serde_json::json;
use std::io;
use std::net::Ipv4Addr;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc::unbounded_channel;
use tokio::task::{LocalSet, spawn_blocking, spawn_local};
use tokio::time::sleep;
use tokio_tungstenite::accept_hdr_async;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use voice_bridge_core::error_code::ErrorCode;

#[derive(Debug, Error)]
pub enum ServeError {
    #[error("engine đang chạy rồi")]
    AlreadyRunning,
    #[error("cổng {0} đang bị chương trình khác dùng")]
    PortInUse(u16),
    #[error(transparent)]
    Io(#[from] io::Error),
}

impl ServeError {
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::AlreadyRunning => ErrorCode::Busy,
            Self::PortInUse(_) => ErrorCode::PortInUse,
            Self::Io(_) => ErrorCode::Internal,
        }
    }
}

/// Engine đã giữ được chỗ của mình, chưa chạy.
pub struct Server {
    config: Config,
    web: TcpListener,
    local: Listener,
    /// Giữ khóa suốt đời engine; hệ điều hành tự nhả khi tiến trình chết kiểu gì cũng vậy.
    _single: Option<std::fs::File>,
}

impl Server {
    pub async fn bind(config: Config) -> Result<Self, ServeError> {
        let single = lock(&config)?;
        let local = listen(&config)?;
        let web = TcpListener::bind((Ipv4Addr::LOCALHOST, config.port))
            .await
            .map_err(|e| match e.kind() {
                io::ErrorKind::AddrInUse => ServeError::PortInUse(config.port),
                _ => e.into(),
            })?;
        Ok(Self {
            config,
            web,
            local,
            _single: single,
        })
    }

    /// Chạy tới khi `stop` xong. Mọi trạng thái nằm trên một luồng, nên không có khóa nào để kẹt.
    pub async fn run(self, stop: impl Future<Output = ()>) {
        LocalSet::new()
            .run_until(run(self, desktop::detect(), stop))
            .await;
    }
}

pub async fn serve(config: Config, stop: impl Future<Output = ()>) -> Result<(), ServeError> {
    Server::bind(config).await?.run(stop).await;
    Ok(())
}

async fn run(server: Server, desktop: Arc<dyn Desktop>, stop: impl Future<Output = ()>) {
    let Server {
        config,
        web,
        local,
        _single,
    } = server;
    if let Err(e) = config.move_old_data() {
        log::warn!("chưa chuyển được dữ liệu cũ, để nguyên chỗ cũ: {e}");
    }
    let reader = config.notify.then(|| notifier::Reader {
        settings_file: config.settings_file.clone(),
        in_app: config.asks_first,
    });
    let windows = Arc::clone(&desktop);
    let user: Arc<dyn UserDesktop> = desktop;
    let engine = Rc::new(Engine::new(config, windows));
    let dictation = Dictation::start(&engine, Arc::clone(&user));
    if let Some(reader) = reader {
        spawn_local(notifier::announce(
            engine.watch(),
            Arc::clone(&user),
            reader,
        ));
    }

    let e = Rc::clone(&engine);
    spawn_local(async move {
        loop {
            match web.accept().await {
                Ok((s, _)) => drop(spawn_local(extension(Rc::clone(&e), s))),
                Err(_) => sleep(Duration::from_millis(100)).await,
            }
        }
    });
    let e = Rc::clone(&engine);
    spawn_local(async move {
        loop {
            match local.accept().await {
                Ok(s) => drop(spawn_local(command(
                    Rc::clone(&e),
                    Rc::clone(&dictation),
                    s,
                ))),
                Err(_) => sleep(Duration::from_millis(100)).await,
            }
        }
    });
    let e = Rc::clone(&engine);
    spawn_local(async move {
        loop {
            sleep(Duration::from_secs(15)).await;
            e.ping(); // giữ service worker của extension không ngủ
        }
    });
    let e = Rc::clone(&engine);
    spawn_local(async move {
        loop {
            sleep(CHECK_STALE).await;
            e.refresh_a_stale_page(Instant::now());
        }
    });
    let e = Rc::clone(&engine);
    spawn_local(async move { e.report_changes().await });
    let e = Rc::clone(&engine);
    spawn_local(async move { e.open_missing().await }); // mở sẵn, để câu đầu tiên không phải đợi
    log::info!("engine sẵn sàng");
    stop.await;
    engine.history.flush().await;
    let _ = spawn_blocking(move || user.leave_clipboard()).await; // không trả lại được thì đã ghi nhật ký
    log::info!("engine đã tắt");
}

fn lock(config: &Config) -> Result<Option<std::fs::File>, ServeError> {
    if cfg!(windows) {
        return Ok(None); // named pipe tự từ chối bản chạy thứ hai
    }
    let file = std::fs::File::create(beside(&config.endpoint, ".lock"))?;
    file.try_lock().map_err(|_| ServeError::AlreadyRunning)?;
    // Đang giữ khóa, nên tệp socket còn sót lại chắc chắn là của tiến trình đã chết.
    match std::fs::remove_file(&config.endpoint) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(Some(file)),
    }
}

fn listen(config: &Config) -> Result<Listener, ServeError> {
    create(&config.endpoint).map_err(|e| match e.kind() {
        // Named pipe đã có chủ thì Windows báo một trong hai lỗi này.
        io::ErrorKind::PermissionDenied | io::ErrorKind::AddrInUse if cfg!(windows) => {
            ServeError::AlreadyRunning
        }
        _ => e.into(),
    })
}

#[cfg(windows)]
fn create(endpoint: &Path) -> io::Result<Listener> {
    ListenerOptions::new().name(name(endpoint)?).create_tokio()
}

/// Chỉ chủ tài khoản nối tới được.
#[cfg(unix)]
fn create(endpoint: &Path) -> io::Result<Listener> {
    use interprocess::os::unix::local_socket::ListenerOptionsExt;
    use std::os::unix::fs::PermissionsExt;
    const PRIVATE: u32 = 0o600;
    let options = || Ok::<_, io::Error>(ListenerOptions::new().name(name(endpoint)?));
    match options()?.mode(PRIVATE as _).create_tokio() {
        // macOS không cho đặt quyền trước khi tạo. Thư mục tạm chứa socket ở đó vốn đã riêng từng người dùng.
        Err(e) if e.kind() == io::ErrorKind::Unsupported => {
            let listener = options()?.create_tokio()?;
            std::fs::set_permissions(endpoint, std::fs::Permissions::from_mode(PRIVATE))?;
            Ok(listener)
        }
        done => done,
    }
}

async fn command(engine: Rc<Engine>, dictation: Rc<Dictation>, stream: Stream) {
    let mut line = String::new();
    let read = BufReader::new((&stream).take(MAX_LINE))
        .read_line(&mut line)
        .await;
    let request = serde_json::from_str(&line).map(object);
    if let Ok(r) = &request
        && r.get("op").is_some_and(|op| op == "watch")
    {
        return stream_state(&engine, &stream).await;
    }
    let reply = match (read, request) {
        (Ok(_), Ok(request)) if request.get("op").is_some_and(|op| op == "talk") => {
            talk(&dictation, &request)
        }
        (Ok(_), Ok(request)) if request.get("op").is_some_and(|op| op == "applySettings") => {
            apply_settings(&engine, &dictation).await
        }
        (Ok(_), Ok(request)) => engine
            .command(request)
            .await
            .unwrap_or_else(|e| e.to_object()),
        _ => Fail::new(ErrorCode::BadCommand, "lệnh không đọc được").to_object(),
    };
    let text = format!("{}\n", serde_json::Value::Object(reply));
    // Bên hỏi có thể đã bỏ đi; kết quả vẫn lấy lại được bằng lệnh `last`.
    let _ = (&stream).write_all(text.as_bytes()).await;
}

/// Lệnh `talk`: phím và nút. Trả lời ngay, việc xảy ra sau đó xem ở trạng thái.
fn talk(dictation: &Dictation, request: &Object) -> Object {
    let action = request.get("action").and_then(serde_json::Value::as_str);
    match action.and_then(Command::parse) {
        Some(command) => {
            dictation.command(command);
            object(json!({"type": "ok"}))
        }
        None => Fail::new(ErrorCode::BadCommand, "không có việc này").to_object(),
    }
}

/// Lệnh `applySettings`: giao diện vừa ghi tệp cài đặt. Nội dung lấy từ tệp chứ không từ lệnh, để engine nào cũng thấy như nhau.
async fn apply_settings(engine: &Rc<Engine>, dictation: &Rc<Dictation>) -> Object {
    let file = engine.config.settings_file.clone();
    let read = move || {
        let loaded = settings::load(&file)?;
        let pages = config::pages(&loaded.settings);
        Ok::<_, io::Error>((loaded.settings, pages))
    };
    match spawn_blocking(read).await {
        Ok(Ok((settings, pages))) => {
            dictation.apply(&settings);
            engine.set_up(settings.is_set_up());
            let engine = Rc::clone(engine);
            spawn_local(async move { engine.choose_sources(pages).await }); // mở trình duyệt mất vài giây, đừng bắt giao diện đợi
            object(json!({"type": "ok"}))
        }
        Ok(Err(e)) => {
            Fail::new(ErrorCode::Internal, format!("không đọc được cài đặt: {e}")).to_object()
        }
        Err(e) => Fail::new(
            ErrorCode::Internal,
            format!("việc đọc cài đặt bị ngắt: {e}"),
        )
        .to_object(),
    }
}

/// Lệnh `watch`: giữ kết nối, mỗi lần trạng thái đổi là một dòng JSON. Chạy tới khi bên kia đóng.
async fn stream_state(engine: &Engine, stream: &Stream) {
    let mut states = engine.watch();
    let (mut from_peer, mut to_peer) = (stream, stream);
    let mut ignored = [0; 64];
    loop {
        let line = match serde_json::to_string(&*states.borrow_and_update()) {
            Ok(json) => json + "\n",
            Err(e) => return log::warn!("không gửi được trạng thái: {e}"),
        };
        if to_peer.write_all(line.as_bytes()).await.is_err() {
            return;
        }
        tokio::select! {
            changed = states.changed() => if changed.is_err() { return },
            read = from_peer.read(&mut ignored) => if !matches!(read, Ok(n) if n > 0) { return },
        }
    }
}

async fn extension(engine: Rc<Engine>, stream: TcpStream) {
    let origin = engine.config.origin.clone();
    let check = |request: &Request, response: Response| {
        let from = request.headers().get("origin");
        if from.is_some_and(|o| o.as_bytes() == origin.as_bytes()) {
            Ok(response)
        } else {
            let mut refused = ErrorResponse::new(None);
            *refused.status_mut() = StatusCode::FORBIDDEN;
            Err(refused)
        }
    };
    // Tin rất nhỏ và gấp: không cho hệ điều hành gom lại, nếu không mỗi tin có thể trễ tới 40 ms.
    if let Err(e) = stream.set_nodelay(true) {
        log::warn!("không tắt được gom gói tin: {e}");
    }
    let Ok(socket) = accept_hdr_async(stream, check).await else {
        return;
    };
    let (mut to_page, mut from_page) = socket.split();
    let (tx, mut rx) = unbounded_channel::<String>();
    let writer = spawn_local(async move {
        while let Some(text) = rx.recv().await {
            if to_page.send(Message::text(text)).await.is_err() {
                break;
            }
        }
    });
    let id = engine.connected(tx);
    while let Some(Ok(message)) = from_page.next().await {
        if let Message::Text(t) = message
            && let Ok(v) = serde_json::from_str(&t)
        {
            engine.on_message(id, object(v));
        }
    }
    writer.abort();
    engine.disconnected(id);
}
