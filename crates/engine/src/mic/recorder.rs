//! Windows, macOS: thư viện `handy-recorder`. Mới chỉ biên dịch được, CHƯA chạy thử trên hai hệ này.

use crate::turn::Fail;
use handy_recorder::{AudioChunk, Channels, Recorder, RecorderConfig, Sink, list_input_devices};
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::task::spawn_blocking;
use tokio::time::timeout;
use voice_bridge_core::audio::{FRAME_SAMPLES, Frame, SAMPLE_RATE};
use voice_bridge_core::error_code::ErrorCode;

struct Forward(UnboundedSender<Box<Frame>>);

impl Sink for Forward {
    fn process_chunk(&mut self, chunk: AudioChunk<'_>) {
        let sample =
            |i: usize| (chunk.samples.get(i).copied().unwrap_or(0.0) * 32_767.0).round() as i16; // `as` tự chặn ở hai đầu
        // Bên nhận đã đóng nghĩa là lượt nói đã xong; phần tiếng tới sau đó là thừa.
        let _ = self.0.send(Box::new(std::array::from_fn(sample)));
    }
}

pub struct Mic {
    recorder: Recorder<Forward>,
    frames: UnboundedReceiver<Box<Frame>>,
}

impl Mic {
    pub async fn open() -> Result<Self, Fail> {
        spawn_blocking(Self::open_blocking)
            .await
            .map_err(|_| Fail::new(ErrorCode::MicrophoneFailed, "không mở được micro"))?
    }

    fn open_blocking() -> Result<Self, Fail> {
        let config = RecorderConfig {
            device: Some(choose_device()?),
            sample_rate: Some(SAMPLE_RATE as u32),
            channels: Channels::MixToMono,
            frames_per_chunk: Some(FRAME_SAMPLES),
            take_headset: false,
        };
        let (tx, frames) = unbounded_channel();
        let recorder = Recorder::open(config).map_err(|e| {
            Fail::new(
                ErrorCode::MicrophoneFailed,
                format!("không mở được micro: {e}"),
            )
        })?;
        recorder
            .start(Forward(tx))
            .map_err(|_| Fail::new(ErrorCode::MicrophoneFailed, "không mở được micro"))?;
        Ok(Self { recorder, frames })
    }

    pub async fn next(&mut self) -> Result<Box<Frame>, Fail> {
        match timeout(Duration::from_secs(2), self.frames.recv()).await {
            Ok(Some(f)) => Ok(f),
            _ => Err(Fail::new(ErrorCode::MicrophoneLost, "micro bị ngắt")),
        }
    }

    pub async fn close(self) {
        // Đóng thiết bị có thể chậm; lượt nói không phải chờ, nhưng phải đóng xong trước khi coi là hết.
        if let Ok(Err(e)) = spawn_blocking(move || self.recorder.close()).await {
            log::warn!("đóng micro không gọn: {e}");
        }
    }
}

/// Micro thật đang cắm, ưu tiên cái mặc định. Không bao giờ chọn đường thu tiếng loa, hay micro ảo của bản Python.
fn choose_device() -> Result<String, Fail> {
    let mut usable: Vec<_> = list_input_devices()
        .map_err(|e| {
            Fail::new(
                ErrorCode::MicrophoneFailed,
                format!("không xem được danh sách micro: {e}"),
            )
        })?
        .into_iter()
        .filter(|d| !d.is_monitor && d.name != "webstt")
        .collect();
    usable.sort_by_key(|d| !d.is_default);
    usable
        .into_iter()
        .next()
        .map(|d| d.id)
        .ok_or_else(|| Fail::new(ErrorCode::NoMicrophone, "không có micro nào đang cắm"))
}
