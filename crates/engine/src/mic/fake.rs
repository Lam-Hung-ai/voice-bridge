//! Micro giả cho bài thử đơn vị. Mỗi luồng một micro, nên các bài thử chạy song song không đụng nhau.

use crate::turn::Fail;
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};
use tokio::time::sleep_until;
use voice_bridge_core::audio::{FRAME_SAMPLES, Frame};
use voice_bridge_core::error_code::ErrorCode;

#[derive(Clone, Copy, PartialEq)]
pub enum Sound {
    Speech,
    Silence,
    /// Chưa cắm micro.
    Missing,
    /// Rút ra khi đang thu.
    Unplugged,
}

thread_local! {
    static SOUND: Cell<Sound> = const { Cell::new(Sound::Speech) };
    static OPEN: Cell<usize> = const { Cell::new(0) };
    static ASKED_FOR: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub fn play(sound: Sound) {
    SOUND.set(sound);
}

/// Số micro đang mở.
pub fn open_now() -> usize {
    OPEN.get()
}

/// Lần mở gần nhất đòi micro nào.
pub fn asked_for() -> Option<String> {
    ASKED_FOR.with_borrow(Clone::clone)
}

pub struct Mic {
    began: Instant,
    frames: u32,
}

impl Mic {
    pub async fn open(chosen: Option<&str>) -> Result<Self, Fail> {
        ASKED_FOR.set(chosen.map(str::to_owned));
        if SOUND.get() == Sound::Missing {
            return Err(Fail::new(ErrorCode::NoMicrophone, "chưa cắm micro"));
        }
        OPEN.set(OPEN.get() + 1);
        Ok(Self {
            began: Instant::now(),
            frames: 0,
        })
    }

    pub async fn next(&mut self) -> Result<Box<Frame>, Fail> {
        self.frames += 1;
        sleep_until((self.began + Duration::from_millis(20) * self.frames).into()).await;
        match SOUND.get() {
            Sound::Unplugged => Err(Fail::new(ErrorCode::MicrophoneLost, "micro bị rút")),
            // Có chỗ nghỉ giữa các tiếng, không thì phần nghe coi cả câu là tiếng ồn nền.
            Sound::Speech if self.frames % 7 < 5 => Ok(Box::new(std::array::from_fn(|i| {
                if i % (FRAME_SAMPLES / 10) < FRAME_SAMPLES / 20 {
                    6000
                } else {
                    -6000
                }
            }))),
            _ => Ok(Box::new([0; FRAME_SAMPLES])),
        }
    }

    pub async fn close(self) {}
}

impl Drop for Mic {
    fn drop(&mut self) {
        OPEN.set(OPEN.get() - 1);
    }
}
