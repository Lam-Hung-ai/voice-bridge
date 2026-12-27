//! Lời nói giả: mỗi từ là một nốt nhạc, nên biết chính xác từ nào mất và mất bao nhiêu ms đầu, cuối.

use std::f64::consts::TAU;
use std::io;
use std::path::Path;

pub const WORDS: [(&str, u32); 6] = [
    ("ba", 400),
    ("bon", 600),
    ("nam", 800),
    ("sau", 1000),
    ("bay", 1250),
    ("tam", 1550),
];
pub const WORD_MS: usize = 140;
const GAP_MS: usize = 70;
const PER_MS: usize = 48;

/// splitmix64: cùng `seed` thì luôn ra cùng một câu.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }
}

/// Một câu nói mẫu.
#[derive(Default, Clone, Copy)]
pub struct Say<'a> {
    pub words: usize,
    /// Sau từ thứ mấy thì nghỉ bao nhiêu ms, thay cho khoảng nghỉ thường.
    pub pauses: &'a [(usize, usize)],
    /// Im lặng ở cuối, ms.
    pub trail: usize,
    pub seed: u64,
}

pub struct Spoken {
    pub text: String,
    pub secs: f64,
}

impl Say<'_> {
    /// Nói NGAY tại thời điểm 0 và nhả phím ngay sau từ cuối, là trường hợp khó nhất. Có tiếng ồn nền như micro thật.
    pub fn samples(&self) -> (String, Vec<i16>) {
        let mut rng = Rng::new(self.seed);
        let mut said: Vec<(&str, u32)> = Vec::new();
        while said.len() < self.words {
            let word = WORDS[rng.next() as usize % WORDS.len()];
            if said.last() != Some(&word) {
                said.push(word); // hai từ giống nhau liền nhau thì nghe như một
            }
        }
        let mut clean = Vec::new();
        let len = WORD_MS * PER_MS;
        for (i, (_, freq)) in said.iter().enumerate() {
            clean.extend((0..len).map(|k| {
                let edge = (k as f64 / 240.0).min((len - k) as f64 / 240.0).min(1.0);
                9000.0 * edge * (TAU * f64::from(*freq) * k as f64 / 48_000.0).sin()
            }));
            if i + 1 < said.len() {
                let pause = self.pauses.iter().find(|(after, _)| *after == i + 1);
                let silence = pause.map_or(GAP_MS, |(_, ms)| *ms) * PER_MS;
                clean.resize(clean.len() + silence, 0.0);
            }
        }
        clean.resize(clean.len() + self.trail * PER_MS, 0.0);
        let noisy = clean
            .iter()
            .map(|v| (v + rng.between(-50.0, 50.0)) as i16)
            .collect();
        let text: Vec<&str> = said.iter().map(|(w, _)| *w).collect();
        (text.join(" "), noisy)
    }

    pub fn write(&self, path: impl AsRef<Path>) -> io::Result<Spoken> {
        let (text, samples) = self.samples();
        write_wav(path, &samples)?;
        Ok(Spoken {
            text,
            secs: samples.len() as f64 / 48_000.0,
        })
    }
}

/// WAV mono 16 bit 48 kHz.
pub fn write_wav(path: impl AsRef<Path>, samples: &[i16]) -> io::Result<()> {
    let data = (samples.len() * 2) as u32;
    let mut file = Vec::with_capacity(44 + samples.len() * 2);
    file.extend(b"RIFF");
    file.extend((36 + data).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16_u32.to_le_bytes());
    file.extend(1_u16.to_le_bytes()); // PCM
    file.extend(1_u16.to_le_bytes()); // mono
    file.extend(48_000_u32.to_le_bytes());
    file.extend(96_000_u32.to_le_bytes());
    file.extend(2_u16.to_le_bytes());
    file.extend(16_u16.to_le_bytes());
    file.extend(b"data");
    file.extend(data.to_le_bytes());
    file.extend(samples.iter().flat_map(|s| s.to_le_bytes()));
    std::fs::write(path, file)
}

/// "Nhận dạng" bằng cách đo cao độ.
pub struct Listener {
    per_10_ms: usize,
    buffer: Vec<f32>,
    heard: Vec<(&'static str, usize)>,
    now: Sound,
    lasted: usize,
    /// Khoảng lặng dài nhất giữa hai từ, tính bằng bước 10 ms.
    hole: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Sound {
    Silence,
    /// Có tiếng nhưng không trúng nốt nào.
    Unknown,
    Word(&'static str),
}

/// Từ đầu và từ cuối nghe được dài bao nhiêu ms, và khoảng lặng dài nhất ở giữa.
#[derive(Clone, Copy, Default)]
pub struct Edges {
    pub first: usize,
    pub last: usize,
    pub hole: usize,
}

impl Listener {
    pub fn new(rate: usize) -> Self {
        Self {
            per_10_ms: rate / 100,
            buffer: Vec::new(),
            heard: Vec::new(),
            now: Sound::Silence,
            lasted: 0,
            hole: 0,
        }
    }

    /// Cửa sổ 20 ms, mỗi bước 10 ms, đếm số lần đổi dấu.
    pub fn feed(&mut self, samples: impl IntoIterator<Item = f32>) {
        self.buffer.extend(samples);
        let step = self.per_10_ms;
        let mut at = 0;
        while self.buffer.len() >= at + 2 * step {
            let sound = classify(&self.buffer[at..at + 2 * step]);
            at += step;
            if sound == self.now {
                self.lasted += 1;
            } else {
                if self.now == Sound::Silence && !self.heard.is_empty() {
                    self.hole = self.hole.max(self.lasted);
                }
                self.end_sound();
                (self.now, self.lasted) = (sound, 1);
            }
        }
        self.buffer.drain(..at);
    }

    fn current(&self) -> Option<&'static str> {
        match self.now {
            Sound::Word(w) if self.lasted >= 3 => Some(w),
            _ => None,
        }
    }

    fn end_sound(&mut self) {
        if let Some(word) = self.current() {
            self.heard.push((word, self.lasted * 10));
        }
    }

    pub fn text(&self) -> String {
        let words: Vec<&str> = self
            .heard
            .iter()
            .map(|(w, _)| *w)
            .chain(self.current())
            .collect();
        words.join(" ")
    }

    /// Hết tiếng: chốt từ đang nghe.
    pub fn finish(&mut self) -> (String, Edges) {
        self.end_sound();
        self.now = Sound::Silence;
        let ms = |h: Option<&(&str, usize)>| h.map_or(0, |(_, ms)| *ms);
        let edges = Edges {
            first: ms(self.heard.first()),
            last: ms(self.heard.last()),
            hole: self.hole * 10,
        };
        (self.text(), edges)
    }
}

fn classify(window: &[f32]) -> Sound {
    if window.iter().fold(0.0_f32, |top, v| top.max(v.abs())) <= 0.06 {
        return Sound::Silence;
    }
    let crossings = window
        .windows(2)
        .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
        .count();
    let freq = crossings as u32 * 25;
    WORDS
        .iter()
        .min_by_key(|(_, f)| f.abs_diff(freq))
        .filter(|(_, f)| f.abs_diff(freq) < 90)
        .map_or(Sound::Unknown, |(w, _)| Sound::Word(w))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hear(samples: &[i16]) -> (String, Edges) {
        let mut listener = Listener::new(48_000);
        listener.feed(samples.iter().map(|s| f32::from(*s) / 32_768.0));
        listener.finish()
    }

    #[test]
    fn every_sentence_is_heard_back_word_for_word() {
        for seed in 0..40 {
            let say = Say {
                words: 14,
                pauses: &[(5, 350), (10, 450)],
                seed,
                ..Say::default()
            };
            let (text, samples) = say.samples();
            let (heard, edges) = hear(&samples);
            assert_eq!(heard, text);
            assert!(edges.first >= WORD_MS - 20 && edges.last >= WORD_MS - 30);
        }
    }

    /// Bộ thử chỉ có nghĩa khi nó nghe ra được tiếng bị mất.
    #[test]
    fn lost_audio_is_noticed() {
        let say = Say {
            words: 8,
            seed: 3,
            ..Say::default()
        };
        let (text, samples) = say.samples();
        let ms = |n: usize| n * PER_MS;
        assert_ne!(hear(&samples[ms(WORD_MS)..]).0, text, "mất từ đầu");
        assert_ne!(
            hear(&samples[..samples.len() - ms(WORD_MS)]).0,
            text,
            "mất từ cuối"
        );
        let (_, edges) = hear(&samples[ms(60)..]);
        assert!(edges.first <= WORD_MS - 50, "mất 60 ms đầu");
        let mut torn = samples[..ms(70)].to_vec();
        torn.extend(vec![0; ms(60)]); // đứt giữa từ thì nghe thành hai từ
        torn.extend(&samples[ms(70)..]);
        assert_ne!(hear(&torn).0, text, "đứt giữa từ");
    }
}
