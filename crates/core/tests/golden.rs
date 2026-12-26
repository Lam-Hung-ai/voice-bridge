//! So phần nghe ra tiếng nói với bản Python (`golden.py`) trên cùng một tín hiệu, từng khung một.

use serde_json::Value;
use voice_bridge_core::audio::{Frame, Recording};

const GOLDEN: &str = include_str!("golden.json");

/// Phải giống hệt `signal` trong golden.py.
fn signal(n: usize) -> Vec<Frame> {
    const TALK: [(usize, usize, i64); 5] = [
        (30, 75, 6000),
        (95, 100, 2500),
        (140, 190, 9000),
        (196, 230, 1200),
        (300, 340, 7000),
    ];
    let mut x: i64 = 1;
    (0..n)
        .map(|f| {
            let amp = TALK
                .iter()
                .find(|(lo, hi, _)| (*lo..*hi).contains(&(f % 400)))
                .map_or(0, |t| t.2);
            std::array::from_fn(|i| {
                let t = (f * 960 + i) as i64;
                x = (x * 1_103_515_245 + 12_345) % (1 << 31);
                let hum = (t % 960 - 480).abs() * 3 - 720;
                let tone = if t % 80 < 40 { amp } else { -amp };
                (hum + tone + x / 65_536 % 241 - 120 + 300).clamp(-32_768, 32_767) as i16
            })
        })
        .collect()
}

#[test]
fn speech_detection_matches_python() {
    let want: Value = serde_json::from_str(GOLDEN).unwrap();
    let mut rec = Recording::new();
    for (i, f) in signal(460).into_iter().enumerate() {
        rec.push(&f);
        if i % 10 != 9 {
            continue;
        }
        let row = &want["levels"][i / 10];
        assert!(
            (rec.last_level() - row[0].as_f64().unwrap()).abs() < 1e-3,
            "độ to ở khung {i}: {} {row}",
            rec.last_level()
        );
        assert_eq!(rec.loud_end(), row[2], "âm cuối ở khung {i}");
        assert_eq!(rec.loud_frames(), row[3], "số khung có tiếng ở khung {i}");
    }
}
