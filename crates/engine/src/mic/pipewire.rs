//! Linux: `pw-record`. Có tiếng sau khoảng 60 ms; thư viện dùng cho các hệ khác mất khoảng 340 ms trên cùng máy, đủ để mất từ đầu.
//! Máy còn chạy PulseAudio (Ubuntu 22.04) thì `pw-record` không thu được gì, và `pw-record` cũ (Ubuntu 24.04, PipeWire 1.0) chưa có
//! `--raw`: hai trường hợp đó dùng `parec`.

use super::{Microphone, choose};
use crate::turn::Fail;
use serde_json::Value;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};
use tokio::sync::OnceCell;
use tokio::time::timeout;
use voice_bridge_core::audio::{FRAME_SAMPLES, Frame};
use voice_bridge_core::error_code::ErrorCode;

pub struct Mic {
    process: Child,
    out: ChildStdout,
}

impl Mic {
    pub async fn open(chosen: Option<&str>) -> Result<Self, Fail> {
        let (source, parec) = tokio::join!(choose_source(chosen), needs_parec());
        let source = source?;
        let failed = || {
            Fail::new(
                ErrorCode::MicrophoneFailed,
                "không mở được micro (PipeWire hay PulseAudio có đang chạy không?)",
            )
        };
        let mut process = recorder(parec, &source)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| failed())?;
        let out = process.stdout.take().ok_or_else(failed)?;
        Ok(Self { process, out })
    }

    pub async fn next(&mut self) -> Result<Box<Frame>, Fail> {
        let mut bytes = [0; FRAME_SAMPLES * 2];
        match timeout(Duration::from_secs(2), self.out.read_exact(&mut bytes)).await {
            Ok(Ok(_)) => {
                let samples = bytes.as_chunks::<2>().0;
                Ok(Box::new(std::array::from_fn(|i| {
                    i16::from_le_bytes(samples[i])
                })))
            }
            _ => Err(Fail::new(ErrorCode::MicrophoneLost, "micro bị ngắt")),
        }
    }

    pub async fn close(mut self) {
        if let Err(e) = self.process.kill().await {
            log::warn!("đóng micro không gọn: {e}");
        }
    }
}

/// Chương trình thu, ghi mẫu thô 48 kHz một kênh ra stdout.
fn recorder(parec_needed: bool, source: &str) -> Command {
    if parec_needed {
        let mut parec = Command::new("parec");
        parec
            .args(["--raw", "--format=s16le", "--rate=48000", "--channels=1"])
            .args(["--latency-msec=20", "--client-name=voice-bridge"])
            .arg(format!("--device={source}"));
        return parec;
    }
    let mut record = Command::new("pw-record");
    record
        .args([
            "--raw",
            "--rate",
            "48000",
            "--channels",
            "1",
            "--format",
            "s16",
        ])
        .args(["--latency", "20ms", "--target", source])
        // Micro bị rút thì dừng hẳn, không lặng lẽ nhảy sang nguồn khác.
        .args([
            "-P",
            "{ node.dont-fallback=true node.dont-reconnect=true }",
            "-",
        ]);
    record
}

async fn needs_parec() -> bool {
    /// Công cụ trên máy không đổi trong lúc chạy, hỏi một lần là đủ.
    static RAW: OnceCell<bool> = OnceCell::const_new();
    let raw = RAW.get_or_init(|| async {
        let help = Command::new("pw-record")
            .arg("--help")
            .stdin(Stdio::null())
            .output();
        help.await.is_ok_and(|out| takes_raw(&out.stdout))
    });
    let (info, raw) = tokio::join!(pactl(&["info"]), raw);
    !raw || is_pulseaudio(&String::from_utf8_lossy(&info))
}

fn takes_raw(help: &[u8]) -> bool {
    help.windows(5).any(|at| at == b"--raw")
}

/// PipeWire đóng vai PulseAudio thì tự xưng `PulseAudio (on PipeWire …)`; PulseAudio thật xưng `pulseaudio`.
fn is_pulseaudio(info: &str) -> bool {
    let server = info.lines().find_map(|l| l.strip_prefix("Server Name: "));
    server.is_some_and(|name| name.trim() == "pulseaudio")
}

async fn pactl(args: &[&str]) -> Vec<u8> {
    let run = Command::new("pactl")
        .env("LC_ALL", "C") // câu trả lời không theo ngôn ngữ của máy
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    run.await.map(|o| o.stdout).unwrap_or_default()
}

/// Micro thật đang cắm. Không bao giờ có đường thu tiếng loa, hay micro ảo của bản Python.
pub async fn list() -> Result<Vec<Microphone>, Fail> {
    let sources = pactl(&["-f", "json", "list", "sources"]).await;
    let sources: Vec<Value> = serde_json::from_slice(&sources).unwrap_or_default();
    Ok(plugged(&sources))
}

async fn choose_source(chosen: Option<&str>) -> Result<String, Fail> {
    let (default, list) = tokio::join!(pactl(&["get-default-source"]), list());
    let default = String::from_utf8_lossy(&default).trim().to_owned();
    choose(&list?, chosen, &default)
        .map(|m| m.id.clone())
        .ok_or_else(|| Fail::new(ErrorCode::NoMicrophone, "không có micro nào đang cắm"))
}

fn plugged(sources: &[Value]) -> Vec<Microphone> {
    let unplugged = |s: &Value| {
        let ports = s["ports"].as_array().map(Vec::as_slice).unwrap_or_default();
        !ports.is_empty() && ports.iter().all(|p| p["availability"] == "not available")
    };
    let sources = sources.iter().filter(|s| !unplugged(s));
    let named = sources.filter_map(|s| {
        let id = s["name"].as_str()?;
        let name = s["description"].as_str().filter(|name| !name.is_empty());
        Some(Microphone {
            id: id.to_owned(),
            name: name.unwrap_or(id).to_owned(),
        })
    });
    let ours = |m: &Microphone| m.id == "voice-bridge" || m.id.ends_with(".monitor");
    named.filter(|m| !ours(m)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_old_pw_record_is_recognised_by_its_help() {
        assert!(takes_raw(b"  -a, --raw  RAW mode\n"));
        assert!(!takes_raw(b"      --latency  Set node latency\n"));
    }

    #[test]
    fn a_real_pulseaudio_is_told_apart_from_pipewire() {
        assert!(is_pulseaudio(
            "Server Name: pulseaudio\nDefault Source: mic\n"
        ));
        assert!(!is_pulseaudio(
            "Server Name: PulseAudio (on PipeWire 1.4.0)\n"
        ));
        assert!(!is_pulseaudio("")); // không hỏi được thì cứ dùng PipeWire như trước
    }

    #[test]
    fn only_a_real_plugged_in_microphone_is_chosen() {
        let port = |a: &str| json!([{ "availability": a }]);
        let all = [
            json!({"name": "voice-bridge"}),
            json!({"name": "loa.monitor"}),
            json!({"name": "tai nghe", "ports": port("not available")}),
            json!({"name": "gắn trong", "ports": port("availability unknown")}),
            json!({"name": "usb", "description": "Micro USB"}),
        ];
        let usable = plugged(&all);
        let names: Vec<_> = usable.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["gắn trong", "Micro USB"]);
        let used = |chosen, default| choose(&usable, chosen, default).map(|m| m.id.as_str());
        assert_eq!(used(None, "usb"), Some("usb"));
        for useless in ["voice-bridge", "loa.monitor", "tai nghe", ""] {
            assert_eq!(used(None, useless), Some("gắn trong"));
        }
        assert_eq!(used(Some("gắn trong"), "usb"), Some("gắn trong"));
        for gone in ["tai nghe", "loa.monitor", "đã bán"] {
            assert_eq!(used(Some(gone), "usb"), Some("usb"), "{gone}");
        }
        assert_eq!(
            choose(&plugged(&all[..3]), Some("usb"), "voice-bridge"),
            None
        );
    }
}
