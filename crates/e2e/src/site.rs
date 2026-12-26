//! Trang chat giả: máy chủ web phục vụ `test/www`, và máy chủ "nhận dạng" qua HTTP hoặc WebSocket.

use crate::speech::{Edges, Listener};
use crate::{Res, lock, pause};
use serde_json::json;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use tungstenite::handshake::server::{Request, Response};
use tungstenite::{Message, WebSocket, accept_hdr};

/// Mỗi lần "nhận dạng" ghi lại từ đầu và từ cuối nghe được bao lâu.
pub type Log = Arc<Mutex<Vec<Edges>>>;

/// Mở hai cổng: `port` cho trang, `port + 1` cho WebSocket.
pub fn serve(port: u16, www: PathBuf) -> Res<Log> {
    let log = Log::default();
    let (pages, sockets) = (
        TcpListener::bind(("127.0.0.1", port))?,
        TcpListener::bind(("127.0.0.1", port + 1))?,
    );
    let l = Arc::clone(&log);
    each_connection(pages, move |s| http(s, &www, &l));
    let l = Arc::clone(&log);
    each_connection(sockets, move |s| dictate(s, &l));
    Ok(log)
}

fn each_connection(
    listener: TcpListener,
    handle: impl Fn(TcpStream) -> Res + Clone + Send + 'static,
) {
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let handle = handle.clone();
            // Trình duyệt bỏ kết nối giữa chừng là chuyện thường: lượt bị hủy, tab tải lại.
            thread::spawn(move || drop(handle(stream)));
        }
    });
}

fn http(stream: TcpStream, www: &Path, log: &Log) -> Res {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let (method, target) = {
        let mut parts = line.split_whitespace();
        (
            parts.next().unwrap_or_default().to_owned(),
            parts.next().unwrap_or_default().to_owned(),
        )
    };
    let mut length = 0;
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse()?;
        }
    }
    let (status, kind, body) = if method == "POST" {
        let mut sound = vec![0; length];
        reader.read_exact(&mut sound)?;
        ("200 OK", "text/plain", recognize(&sound, log)?.into_bytes())
    } else {
        let name = target.split('?').next().unwrap_or_default();
        let name = name.trim_start_matches('/');
        let kind = if name.ends_with(".js") {
            "text/javascript"
        } else {
            "text/html"
        };
        let plain = !name.contains('/') && !name.starts_with('.');
        match std::fs::read(www.join(name)) {
            Ok(body) if plain => ("200 OK", kind, body),
            _ => ("404 Not Found", "text/plain", Vec::new()),
        }
    };
    let mut stream = reader.into_inner();
    write!(
        stream,
        "HTTP/1.1 {status}\r\ncontent-type: {kind}; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(&body)?;
    Ok(())
}

/// Âm thanh từ `MediaRecorder`, hoặc mẫu f32 có dòng đầu `F32 <tần số>`.
fn recognize(sound: &[u8], log: &Log) -> Res<String> {
    let mut args: Vec<String> = Vec::new();
    let mut data = sound;
    if sound.starts_with(b"F32 ") {
        let end = sound.iter().position(|b| *b == b'\n').unwrap_or(0);
        let rate = std::str::from_utf8(&sound[4..end])?.trim().to_owned();
        args = ["-f", "f32le", "-ar", &rate, "-ac", "1"]
            .map(str::to_owned)
            .to_vec();
        data = &sound[end + 1..];
    }
    let mut ffmpeg = Command::new("ffmpeg")
        .args(["-loglevel", "error"])
        .args(args)
        .args(["-i", "-", "-f", "f32le", "-ar", "16000", "-ac", "1", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut decoded = Vec::new();
    thread::scope(|s| {
        if let Some(mut stdin) = ffmpeg.stdin.take() {
            s.spawn(move || stdin.write_all(data)); // ghi và đọc cùng lúc, nếu không hai bên chờ nhau
        }
        if let Some(out) = &mut ffmpeg.stdout {
            let _ = out.read_to_end(&mut decoded);
        }
    });
    ffmpeg.wait()?;
    let mut listener = Listener::new(16_000);
    listener.feed(floats(&decoded));
    let (text, edges) = listener.finish();
    lock(log).push(edges);
    Ok(text)
}

fn floats(bytes: &[u8]) -> impl Iterator<Item = f32> + '_ {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
}

/// Tham số trên URL quyết định trang giả cư xử thế nào, xem `test/www/d.html`.
struct Query(HashMap<String, String>);

impl Query {
    fn parse(text: &str) -> Self {
        let pairs = text.split('&').filter_map(|p| p.split_once('='));
        Self(
            pairs
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .filter(|(_, v)| !v.is_empty())
                .collect(),
        )
    }

    fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    fn number(&self, key: &str) -> u64 {
        self.0.get(key).and_then(|v| v.parse().ok()).unwrap_or(0)
    }
}

fn dictate(stream: TcpStream, log: &Log) -> Res {
    stream.set_nodelay(true)?; // không gom gói tin: tin nhỏ sẽ trễ thêm tới 40 ms
    let mut query = Query::parse("");
    let read_query = |request: &Request, response: Response| {
        query = Query::parse(request.uri().query().unwrap_or_default());
        pause(query.number("conn")); // máy chủ nối chậm
        Ok(response)
    };
    let mut socket = accept_hdr(stream, read_query).map_err(|e| e.to_string())?;
    let mut listener = Listener::new(query.number("rate") as usize);
    let mut seen = String::new();
    // Tin chữ là lệnh dừng. Mất kết nối thì vẫn chốt và ghi lại phần đã nghe.
    while let Ok(Message::Binary(sound)) = socket.read() {
        listener.feed(floats(&sound));
        if query.number("interim") > 0 && listener.text() != seen {
            seen = listener.text();
            say(&mut socket, &json!({"text": seen}))?;
        }
    }
    pause(query.number("final"));
    let (mut text, edges) = listener.finish();
    lock(log).push(edges);
    if query.has("cham") {
        text.push('.');
    }
    if query.has("fix") {
        // Bản sửa cuối về trễ.
        let words: Vec<&str> = text.split_whitespace().collect();
        if words.len() > 2 {
            say(
                &mut socket,
                &json!({"text": words[..words.len() - 2].join(" ")}),
            )?;
            pause(query.number("fix"));
        }
    }
    say(&mut socket, &json!({"text": text, "final": true}))?;
    if query.number("bao") > 0 {
        say(&mut socket, &json!({"type": "xong", "ok": true}))?;
    }
    if query.has("sau") {
        pause(query.number("sau")); // chữ còn đến sau cả tin báo xong
        say(&mut socket, &json!({"text": format!("{text} tam")}))?;
    }
    let _ = socket.close(None);
    while socket.read().is_ok() {} // đợi trình duyệt đóng, nếu không tin cuối có thể mất
    Ok(())
}

fn say(socket: &mut WebSocket<TcpStream>, message: &serde_json::Value) -> Res {
    socket.send(Message::text(message.to_string()))?;
    Ok(())
}
