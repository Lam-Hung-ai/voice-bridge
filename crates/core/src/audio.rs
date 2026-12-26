//! Bản thu của một lượt nói, kèm độ to từng khung. Giữ lại hết để phát lại được khi trang hỏng.

use std::collections::VecDeque;

pub const FRAME_MS: usize = 20;
pub const SAMPLE_RATE: usize = 48_000;
pub const FRAME_SAMPLES: usize = SAMPLE_RATE * FRAME_MS / 1000;
/// Giữ 120 ms sau âm cuối: phụ âm cuối thường rất nhỏ.
pub const HANG: usize = 6;

/// Dưới mức này luôn là im lặng.
const QUIET_FLOOR: f64 = 40.0;
/// To hơn nền chừng này lần thì tính là có tiếng. Nền thật trong dải giọng nói rất phẳng: p95 chỉ bằng 1,3 lần p5.
const RISE: f64 = 1.7;
/// Nhỏ hơn giọng chính chừng này lần thì là tiếng động trong phòng, không phải lời nói.
const DEEP: f64 = 20.0;
/// Lọc bỏ dưới 200 Hz (Butterworth bậc 2 ở 12 kHz).
const HP: [f64; 3] = [0.9286, -1.8521, 0.8623];
/// Số khung gần nhất dùng để đo nền: 5 giây.
const RECENT: usize = 250;

pub type Frame = [i16; FRAME_SAMPLES];

#[derive(Default)]
struct HighPass {
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

#[derive(Default)]
pub struct Recording {
    frames: Vec<Frame>,
    levels: Vec<f64>,
    recent: VecDeque<f64>,
    threshold: f64,
    loud_end: usize,
    filter: Option<HighPass>,
    floor: f64,
    top: f64,
    stopping: bool,
    closed: bool,
}

impl Recording {
    pub fn new() -> Self {
        Self {
            threshold: QUIET_FLOOR,
            ..Self::default()
        }
    }

    pub fn push(&mut self, frame: &Frame) {
        let v = self.level(frame);
        self.frames.push(*frame);
        self.levels.push(v);
        if self.recent.len() == RECENT {
            self.recent.pop_front();
        }
        self.recent.push_back(v);
        let n = self.levels.len();
        if n >= 25 && n.is_multiple_of(5) {
            self.recalibrate();
        } else if v >= self.threshold {
            self.loud_end = n;
        }
    }

    /// Ngưỡng theo tiếng ồn nền, nhưng không vượt 1/4 mức giọng (trừ khi cả lượt chỉ có nền). Áp dụng lại cho cả các khung trước.
    fn recalibrate(&mut self) {
        let mut s: Vec<f64> = self.recent.iter().copied().collect();
        s.sort_by(f64::total_cmp);
        (self.floor, self.top) = (s[s.len() / 20], s[s.len() * 95 / 100]);
        self.threshold = (RISE * self.floor)
            .max(self.top / DEEP)
            .min((self.top / 4.0).max(1.4 * self.floor))
            .max(QUIET_FLOOR);
        self.loud_end = self
            .levels
            .iter()
            .rposition(|v| *v >= self.threshold)
            .map_or(0, |i| i + 1);
    }

    /// Độ to trong dải giọng nói. Bỏ phần dưới 200 Hz: tiếng ù của quạt, bàn, micro nằm hết ở đó và to hơn cả giọng.
    fn level(&mut self, frame: &Frame) -> f64 {
        let sum = |c: &[i16]| c.iter().map(|s| f64::from(*s)).sum::<f64>();
        // Khởi đầu ngay tại mức lệch sẵn có, khỏi tạo tiếng bụp giả.
        let start = sum(&frame[..4]);
        let f = self.filter.get_or_insert(HighPass {
            x1: start,
            x2: start,
            ..HighPass::default()
        });
        let mut energy = 0.0;
        for c in frame.as_chunks::<4>().0 {
            let x = sum(c); // 12 kHz là đủ
            let y = HP[0] * (x - 2.0 * f.x1 + f.x2) - HP[1] * f.y1 - HP[2] * f.y2;
            (f.x2, f.x1, f.y2, f.y1) = (f.x1, x, f.y1, y);
            energy += y * y;
        }
        (energy / (FRAME_SAMPLES / 4) as f64).sqrt() / 4.0
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub fn frame(&self, i: usize) -> Option<&Frame> {
        self.frames.get(i)
    }

    /// Có khung nào trong khoảng này đủ to không. Khoảng vượt quá bản thu thì cắt bớt.
    pub fn loud(&self, from: usize, to: usize) -> bool {
        let to = to.min(self.levels.len());
        from < to && self.levels[from..to].iter().any(|v| *v >= self.threshold)
    }

    /// Chắc chắn là im lặng, bỏ đi được. Chặt hơn `!loud`: người dùng nói liền một mạch từ đầu thì mức nền bị đo theo
    /// chính giọng họ, và `!loud` có thể là tiếng nói. Khung chưa thu tới thì không xét.
    pub fn surely_quiet(&self, from: usize, to: usize) -> bool {
        let to = to.min(self.levels.len());
        from < to
            && self.levels[from..to]
                .iter()
                .all(|v| *v < QUIET_FLOOR || (*v < self.threshold && *v < self.top / 4.0))
    }

    /// Vị trí ngay sau khung có tiếng cuối cùng; 0 nếu chưa có tiếng nào.
    pub fn loud_end(&self) -> usize {
        self.loud_end
    }

    pub fn loud_frames(&self) -> usize {
        self.levels.iter().filter(|v| **v >= self.threshold).count()
    }

    pub fn has_speech(&self) -> bool {
        self.loud_frames() >= 4
    }

    /// Độ to của khung mới nhất, cho sóng âm trên giao diện.
    pub fn last_level(&self) -> f64 {
        self.levels.last().copied().unwrap_or(0.0)
    }

    pub fn floor_and_top(&self) -> (f64, f64) {
        (self.floor, self.top)
    }

    pub fn seconds(&self) -> f64 {
        (self.frames.len() * FRAME_MS) as f64 / 1000.0
    }

    /// Người dùng đã nhả phím và phần tiếng còn nằm trong bộ đệm của micro đã tới đủ.
    pub fn stopping(&self) -> bool {
        self.stopping
    }

    pub fn set_stopping(&mut self) {
        self.stopping = true;
    }

    /// Không còn khung nào tới nữa.
    pub fn closed(&self) -> bool {
        self.closed
    }

    pub fn close(&mut self) {
        self.stopping = true;
        self.closed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(a: i16) -> Frame {
        std::array::from_fn(|i| if i % 80 < 40 { a } else { -a })
    }

    #[test]
    fn an_even_loud_sound_is_never_surely_quiet() {
        let mut rec = Recording::new();
        for _ in 0..60 {
            rec.push(&tone(6000));
        }
        assert!(!rec.loud(0, 60), "đều đều thì coi là tiếng nền");
        assert!(!rec.surely_quiet(0, 4), "nhưng không được bỏ");
        for _ in 0..60 {
            rec.push(&tone(300));
        }
        assert!(rec.surely_quiet(70, 74), "nhỏ hơn hẳn giọng đã nghe");
        assert!(!rec.surely_quiet(58, 62));
    }
}
