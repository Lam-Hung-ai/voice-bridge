//! Linux: `pw-record`. Có tiếng sau khoảng 60 ms; thư viện dùng cho các hệ khác mất khoảng 340 ms trên cùng máy, đủ để mất từ đầu.

use super::{Microphone, choose};
use crate::turn::Fail;
use serde_json::Value;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, ChildStdout, Command};
use tokio::time::timeout;
use voice_bridge_core::audio::{FRAME_SAMPLES, Frame};
use voice_bridge_core::error_code::ErrorCode;

pub struct Mic {
    process: Child,
    out: ChildStdout,
}

impl Mic {
    pub async fn open(chosen: Option<&str>) -> Result<Self, Fail> {
        let source = choose_source(chosen).await?;
        let failed = || {
            Fail::new(
                ErrorCode::MicrophoneFailed,
                "không mở được micro (PipeWire có đang chạy không?)",
            )
        };
        let mut process = Command::new("pw-record")
            .args([
                "--raw",
                "--rate",
                "48000",
                "--channels",
                "1",
                "--format",
                "s16",
            ])
            .args(["--latency", "20ms", "--target", &source])
            // Micro bị rút thì dừng hẳn, không lặng lẽ nhảy sang nguồn khác.
            .args([
                "-P",
                "{ node.dont-fallback=true node.dont-reconnect=true }",
                "-",
            ])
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

async fn pactl(args: &[&str]) -> Vec<u8> {
    let run = Command::new("pactl")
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
    let ours = |m: &Microphone| m.id == "webstt" || m.id.ends_with(".monitor");
    named.filter(|m| !ours(m)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_a_real_plugged_in_microphone_is_chosen() {
        let port = |a: &str| json!([{ "availability": a }]);
        let all = [
            json!({"name": "webstt"}),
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
        for useless in ["webstt", "loa.monitor", "tai nghe", ""] {
            assert_eq!(used(None, useless), Some("gắn trong"));
        }
        assert_eq!(used(Some("gắn trong"), "usb"), Some("gắn trong"));
        for gone in ["tai nghe", "loa.monitor", "đã bán"] {
            assert_eq!(used(Some(gone), "usb"), Some("usb"), "{gone}");
        }
        assert_eq!(choose(&plugged(&all[..3]), Some("usb"), "webstt"), None);
    }
}
