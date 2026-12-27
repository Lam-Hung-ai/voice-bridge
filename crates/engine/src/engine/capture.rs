//! Thu tiếng của một lượt, từ micro hoặc từ tệp. Không biết gì về trang chat.

use super::Engine;
use crate::mic::Mic;
use crate::turn::{Fail, Turn};
use std::process::Stdio;
use std::rc::Rc;
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt;
use tokio::time::sleep_until;
use voice_bridge_core::audio::{FRAME_MS, FRAME_SAMPLES, Frame, HANG};
use voice_bridge_core::error_code::ErrorCode;

const FRAME: Duration = Duration::from_millis(FRAME_MS as u64);
/// Nhả phím sớm khi chưa dứt lời: thu thêm tối đa chừng này.
const AFTER_RELEASE: Duration = Duration::from_millis(300);
/// Tiếng nói ngay trước lúc nhả phím còn nằm trong bộ đệm của micro.
const IN_THE_BUFFER: Duration = Duration::from_millis(60);
pub(super) const LONGEST_TURN: Duration = Duration::from_secs(600);

impl Engine {
    pub(super) async fn capture(self: Rc<Self>, t: Rc<Turn>) {
        if let Err(e) = self.record(&t).await {
            if t.recording.borrow().is_empty() {
                t.finish(e.to_object());
                t.cancel();
            } else {
                t.warnings.borrow_mut().push(e.message);
            }
            t.end();
        }
        t.recording.borrow_mut().close();
        t.closed_at.set(Some(Instant::now()));
        if t.file.is_some() {
            self.state.borrow_mut().release(&t);
        }
        if let Some(entry) = t.entry {
            self.history.end_audio(entry.id);
        }
        self.remember(&t).await;
    }

    async fn record(&self, t: &Turn) -> Result<(), Fail> {
        let mut source = match &t.file {
            Some(path) => Source::file(path).await?,
            None => {
                let chosen = self.state.borrow().microphone.clone();
                Source::Mic(Box::new(Mic::open(chosen.as_deref()).await?))
            }
        };
        t.ready.send_replace(true);
        let result = self.take_frames(&mut source, t).await;
        if let Source::Mic(mic) = source {
            mic.close().await;
        }
        result
    }

    async fn take_frames(&self, source: &mut Source, t: &Turn) -> Result<(), Fail> {
        loop {
            let frame = source.next(t).await?;
            if t.first_frame_at.get().is_none() {
                t.first_frame_at.set(Some(Instant::now()));
            }
            t.recording.borrow_mut().push(&frame);
            if let Some(entry) = t.entry {
                self.history.audio(entry.id, &frame); // ghi ngay, để tắt đột ngột cũng không mất
            }
            if t.cancelled.get() && t.file.is_some() {
                return Ok(());
            }
            if t.started.elapsed() > LONGEST_TURN && t.stopped_at.get().is_none() {
                t.warnings.borrow_mut().push("quá 10 phút, tự dừng".into());
                t.end();
            }
            let Some(stopped) = t.stopped_at.get() else {
                continue;
            };
            if stopped.elapsed() < IN_THE_BUFFER {
                continue;
            }
            // Hủy thì cũng lấy nốt phần đã nói trước lúc hủy, không thì hoàn tác ra câu cụt từ cuối. Không thu thêm gì nữa.
            if t.cancelled.get() {
                return Ok(());
            }
            let mut rec = t.recording.borrow_mut();
            rec.set_stopping();
            if rec.len() - rec.loud_end() >= HANG || stopped.elapsed() > AFTER_RELEASE {
                return Ok(());
            }
        }
    }
}

/// Tiếng tới từ micro, hoặc từ một tệp phát đúng nhịp như người nói thật (để đo và thử).
enum Source {
    Mic(Box<Mic>),
    File {
        samples: Vec<i16>,
        began: Instant,
        next: usize,
    },
}

impl Source {
    async fn file(path: &std::path::Path) -> Result<Self, Fail> {
        let unreadable = || Fail::new(ErrorCode::FileUnreadable, "không đọc được file âm thanh");
        let mut ffmpeg = tokio::process::Command::new("ffmpeg")
            .args(["-loglevel", "error", "-i"])
            .arg(path)
            .args(["-f", "s16le", "-ar", "48000", "-ac", "1", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| unreadable())?;
        let mut bytes = Vec::new();
        if let Some(out) = &mut ffmpeg.stdout {
            out.read_to_end(&mut bytes)
                .await
                .map_err(|_| unreadable())?;
        }
        let samples: Vec<i16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| i16::from_le_bytes(*b))
            .collect();
        if samples.len() < FRAME_SAMPLES {
            return Err(unreadable());
        }
        Ok(Self::File {
            samples,
            began: Instant::now(),
            next: 0,
        })
    }

    async fn next(&mut self, t: &Turn) -> Result<Box<Frame>, Fail> {
        match self {
            Self::Mic(mic) => mic.next().await,
            Self::File {
                samples,
                began,
                next,
            } => {
                *next += 1;
                sleep_until((*began + FRAME * *next as u32).into()).await;
                let from = (*next - 1) * FRAME_SAMPLES;
                let frame = samples
                    .get(from..from + FRAME_SAMPLES)
                    .and_then(|s| Frame::try_from(s).ok());
                if frame.is_none() {
                    t.end(); // hết file coi như nhả phím
                }
                Ok(Box::new(frame.unwrap_or([0; FRAME_SAMPLES])))
            }
        }
    }
}
