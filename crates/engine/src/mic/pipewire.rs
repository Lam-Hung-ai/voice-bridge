//! Linux: `pw-record`. Có tiếng sau khoảng 60 ms; thư viện dùng cho các hệ khác mất khoảng 340 ms trên cùng máy, đủ để mất từ đầu.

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
    pub async fn open() -> Result<Self, Fail> {
        let source = choose_source().await?;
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

/// Micro thật đang cắm, ưu tiên cái mặc định. Không bao giờ chọn đường thu tiếng loa, hay micro ảo của bản Python.
async fn choose_source() -> Result<String, Fail> {
    let (default, list) = tokio::join!(
        pactl(&["get-default-source"]),
        pactl(&["-f", "json", "list", "sources"])
    );
    let default = String::from_utf8_lossy(&default).trim().to_owned();
    let sources: Vec<Value> = serde_json::from_slice(&list).unwrap_or_default();
    pick(&sources, &default)
        .ok_or_else(|| Fail::new(ErrorCode::NoMicrophone, "không có micro nào đang cắm"))
}

fn pick(sources: &[Value], default: &str) -> Option<String> {
    let unplugged = |s: &Value| {
        let ports = s["ports"].as_array().map(Vec::as_slice).unwrap_or_default();
        !ports.is_empty() && ports.iter().all(|p| p["availability"] == "not available")
    };
    let usable: Vec<&str> = sources
        .iter()
        .filter(|s| !unplugged(s))
        .filter_map(|s| s["name"].as_str())
        .filter(|n| *n != "webstt" && !n.ends_with(".monitor"))
        .collect();
    let best = usable.iter().find(|n| **n == default).or(usable.first())?;
    Some((*best).to_owned())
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
            json!({"name": "usb"}),
        ];
        assert_eq!(pick(&all, "usb").as_deref(), Some("usb"));
        for useless in ["webstt", "loa.monitor", "tai nghe", ""] {
            assert_eq!(pick(&all, useless).as_deref(), Some("gắn trong"));
        }
        assert_eq!(pick(&all[..3], "webstt"), None);
    }
}
