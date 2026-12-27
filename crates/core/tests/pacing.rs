//! Micro giả giao tiếng từng cục, trang giả xếp lịch như `play` trong ext/page.js. Kiểm cái người dùng nghe thấy:
//! không mất âm nào, không đứt giữa từ, không bấm dừng sớm, và không chậm hơn mức cần.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "bài thử: hỏng thì panic là đúng"
)]

use std::collections::VecDeque;
use voice_bridge_core::audio::{Frame, HANG, Recording};
use voice_bridge_core::pacer::{Pacer, Progress, Send};

struct Case {
    name: &'static str,
    /// Các đoạn có tiếng, theo khung; người dùng nhả phím ngay sau đoạn cuối.
    speech: &'static [(usize, usize)],
    /// Micro giao bao nhiêu khung một lần.
    burst: usize,
    /// Trang mở micro sau bao lâu, ms.
    opens_at: usize,
    /// Luồng chính của trang đứng im trong khoảng này, ms.
    stall: std::ops::Range<usize>,
    /// Chưa có lượt nào chạy trên trang này kể từ lúc nó mở.
    fresh: bool,
    /// Biên độ tiếng ồn nền. Trên 40 thì không chắc là im lặng cho tới khi nghe thấy giọng.
    noise: i16,
    /// Từ lúc dứt lời tới lúc được phép bấm dừng, ms.
    slowest_end: usize,
}

const WANT: f64 = 100.0;

fn frame(a: i16) -> Frame {
    std::array::from_fn(|i| if i % 80 < 40 { a } else { -a })
}

/// Lời nói lên xuống theo âm tiết; âm đều đều là tiếng quạt, không phải giọng.
fn voice(n: usize) -> i16 {
    if n % 10 < 8 { 6000 } else { 700 }
}

/// Chạy từng ms. Trả về: khung thu nào phát lúc nào, lúc báo đã phát hết, số lần đứt tiếng.
fn play(c: &Case) -> (Vec<(usize, f64)>, usize, usize) {
    let end = c.speech.last().unwrap().1;
    let mut rec = Recording::new();
    let mut pacer = Pacer::new(2, 0);
    if c.fresh {
        pacer = pacer.for_fresh_page();
    }
    let (mut inbox, mut played) = (VecDeque::<Send>::new(), Vec::new());
    let (mut at, mut gaps) = (0.0_f64, 0);
    for now in 0..60_000 {
        let captured = now / 20 / c.burst * c.burst;
        while rec.len() < captured && !rec.closed() {
            let n = rec.len();
            let loud = c.speech.iter().any(|(a, b)| (*a..*b).contains(&n));
            rec.push(&frame(if loud { voice(n) } else { c.noise }));
            if n + 1 >= end + HANG {
                rec.close();
            }
        }
        if now < c.opens_at {
            continue;
        }
        while let Some(s) = pacer.next(&rec, now as f64) {
            inbox.push_back(s);
        }
        // Mỗi khung là một tin riêng: trang có thể đứng ngay giữa hai tin.
        if !c.stall.contains(&now) {
            for s in inbox.drain(..inbox.len().min(1)) {
                let cur = now as f64;
                if s.first {
                    at = cur + (WANT - s.waiting_ms as f64).max(60.0);
                } else if at < cur {
                    gaps += 1;
                    at = cur + WANT;
                }
                let lead = at - cur;
                played.push((s.frame, at));
                at += 20.0;
                let p = Progress {
                    seq: s.seq,
                    gaps,
                    lead,
                    want: WANT,
                };
                pacer.report(p, &rec, cur);
            }
        }
        if pacer.check(&rec, now as f64) {
            return (played, now, pacer.stats.gaps);
        }
    }
    panic!("{}: không bao giờ phát hết", c.name);
}

#[test]
fn nothing_is_lost_broken_or_late() {
    let none = 0..0;
    let cases = [
        Case {
            name: "nói sau khi trang đã mở",
            speech: &[(30, 90)],
            burst: 1,
            opens_at: 150,
            stall: none.clone(),
            fresh: false,
            noise: 20,
            slowest_end: 290,
        },
        Case {
            name: "micro giao từng cục 40 ms",
            speech: &[(30, 90), (120, 160)],
            burst: 2,
            opens_at: 150,
            stall: none.clone(),
            fresh: false,
            noise: 20,
            slowest_end: 310,
        },
        Case {
            name: "nói ngay lúc nhấn, có nghỉ giữa câu nên đuổi kịp",
            speech: &[(0, 60), (90, 150)],
            burst: 1,
            opens_at: 300,
            stall: none.clone(),
            fresh: false,
            noise: 20,
            slowest_end: 350,
        },
        Case {
            name: "nói ngay lúc nhấn, không nghỉ: chỉ trễ bằng lúc trang mở chậm",
            speech: &[(0, 100)],
            burst: 1,
            opens_at: 300,
            stall: none.clone(),
            fresh: false,
            noise: 20,
            slowest_end: 580,
        },
        Case {
            name: "phòng ồn, nói sau khi nhấn một lúc: không chắc là im lặng thì không bỏ",
            speech: &[(30, 90)],
            burst: 2,
            opens_at: 200,
            stall: none.clone(),
            fresh: false,
            noise: 300,
            slowest_end: 450,
        },
        Case {
            name: "phòng ồn, có nghỉ giữa câu: nghe được giọng rồi thì đuổi kịp",
            speech: &[(0, 60), (90, 150)],
            burst: 2,
            opens_at: 300,
            stall: none.clone(),
            fresh: false,
            noise: 300,
            slowest_end: 350,
        },
        Case {
            name: "trang bận 80 ms giữa câu",
            speech: &[(30, 130)],
            burst: 2,
            opens_at: 150,
            stall: 1500..1580,
            fresh: false,
            noise: 20,
            slowest_end: 310,
        },
        Case {
            name: "trang vừa mở, đứng ngay sau tin đầu",
            speech: &[(0, 60)],
            burst: 1,
            opens_at: 600,
            stall: 601..690,
            fresh: true,
            noise: 20,
            slowest_end: 900,
        },
        Case {
            name: "trang vừa mở, đứng 200 ms giữa câu",
            speech: &[(0, 60)],
            burst: 1,
            opens_at: 600,
            stall: 900..1100,
            fresh: true,
            noise: 20,
            slowest_end: 900,
        },
        Case {
            name: "trang bận đúng lúc nhận khung cuối",
            speech: &[(30, 90)],
            burst: 1,
            opens_at: 150,
            stall: 1780..2100,
            fresh: false,
            noise: 20,
            slowest_end: 700,
        },
    ];
    for c in cases {
        let (played, done, gaps) = play(&c);
        let loud: Vec<usize> = c.speech.iter().flat_map(|(a, b)| *a..*b).collect();
        let heard: Vec<usize> = played
            .iter()
            .map(|p| p.0)
            .filter(|f| loud.contains(f))
            .collect();
        assert_eq!(
            heard, loud,
            "{}: mọi âm phát đúng một lần, đúng thứ tự",
            c.name
        );
        for w in played.windows(2) {
            let ((a, ta), (b, tb)) = (w[0], w[1]);
            let inside_word = loud.contains(&a) && loud.contains(&b) && b == a + 1;
            assert!(
                !inside_word || tb - ta < 20.5 || !c.stall.is_empty() && gaps > 0 && !c.fresh,
                "{}: đứt giữa từ ở khung {a}",
                c.name
            );
        }
        let end = *loud.last().unwrap();
        let (_, last_at) = played.iter().find(|p| p.0 == end).unwrap();
        assert!(
            done as f64 >= last_at + 20.0,
            "{}: bấm dừng khi âm cuối chưa phát xong",
            c.name
        );
        let late = done - (end + 1) * 20;
        assert!(
            late <= c.slowest_end,
            "{}: dừng sau {late} ms, muốn {}",
            c.name,
            c.slowest_end
        );
        // Âm đầu mỗi đoạn còn nguyên phần lấy hơi phía trước.
        for (start, _) in c.speech.iter().filter(|(s, _)| *s >= 3) {
            for f in start - 3..*start {
                assert!(
                    played.iter().any(|p| p.0 == f),
                    "{}: cắt mất khung {f} ngay trước âm",
                    c.name
                );
            }
        }
    }
}

#[test]
fn after_a_rewind_the_word_is_played_again_from_its_start() {
    let mut rec = Recording::new();
    for n in 0..60 {
        rec.push(&frame(if (20..40).contains(&n) { 6000 } else { 20 }));
    }
    let mut pacer = Pacer::new(2, 0);
    let sent = (0..2000).find_map(|now| pacer.next(&rec, f64::from(now)).filter(|s| s.frame == 30));
    assert!(sent.is_some(), "phải đang ở giữa từ");
    pacer.rewind(&rec);
    let again = pacer.next(&rec, 1000.0).unwrap();
    assert!(again.first && again.frame <= 20, "{again:?}");
}
