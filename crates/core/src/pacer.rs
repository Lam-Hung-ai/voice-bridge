//! Đưa âm thanh vào trang sớm nhất có thể mà không hụt tiếng.
//!
//! Trang xếp lịch phát trước một đoạn đệm (`want`, tự học theo độ bận của trang) và sau mỗi khung báo lại đệm còn bao nhiêu.
//! Ở đây: có khung là gửi ngay, chỉ giữ lại khi trang đã đủ đệm. Phần giữ lại thì đuổi kịp bằng cách bỏ bớt khoảng lặng.

use crate::audio::{FRAME_MS, HANG, Recording};

const MS: f64 = FRAME_MS as f64;
/// Đệm giả định cho tới khi trang báo số thật.
const FIRST_WANT: f64 = 100.0;
/// Đệm mỏng nhất cho khung đầu tiên. Phải khớp với `play` trong ext/page.js: mỏng hơn thì lượt đầu trên trang vừa mở bị đứt giữa từ.
const THINNEST: f64 = 60.0;
/// Trang nhận trước được nhiều nhất chừng này; `ROOM` trong ext/page.js.
const THICKEST: f64 = 240.0;
/// Luôn chừa chừng này khung lặng trước âm kế tiếp: phụ âm đầu có thể nhỏ hơn ngưỡng.
const LEAD_IN: usize = 3;
/// Khoảng lặng giữa hai câu không bị rút ngắn dưới chừng này khung, để trang còn nhận ra ranh giới câu.
const SHORTEST_PAUSE: usize = 6;
/// Trễ nhiều thì rút ngắn mạnh hơn.
const SHORTEST_PAUSE_WHEN_LATE: usize = 3;
const LATE: usize = 12;
/// Micro giao tiếng từng cục khoảng 40 ms, nên lệch chừng này chưa phải là trễ.
const SLACK: f64 = 2.0 * MS;

/// Trang báo về sau khi xếp lịch một khung.
#[derive(Debug, Clone, Copy)]
pub struct Progress {
    /// Số thứ tự của khung vừa xếp lịch.
    pub seq: usize,
    /// Tổng số lần trang hết âm thanh để phát.
    pub gaps: usize,
    /// Đệm còn lại ngay trước khung này, ms.
    pub lead: f64,
    /// Đệm trang muốn có, ms.
    pub want: f64,
}

/// Gửi khung `frame` của bản thu, mang số thứ tự `seq`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Send {
    pub seq: usize,
    pub frame: usize,
    /// Khung đầu tiên từ lúc trang mở micro: trang bắt đầu xếp lịch lại từ đây.
    pub first: bool,
    /// Còn bao nhiêu ms tiếng chờ gửi ngay sau khung này. Trang bớt đệm ban đầu đi chừng đó.
    pub waiting_ms: usize,
}

#[derive(Debug, Default, Clone)]
pub struct PacerStats {
    pub skipped: usize,
    /// Trang hết tiếng để phát đúng lúc đang nói.
    pub gaps: usize,
    /// Hết tiếng lúc im lặng, vô hại.
    pub quiet_gaps: usize,
    pub lead: Option<(f64, f64)>,
    pub want: f64,
}

pub struct Pacer {
    pos: usize,
    /// Đệm không bao giờ mỏng hơn chừng này, dù trang nói cần ít hơn.
    least: f64,
    tail: f64,
    quiet: usize,
    first: bool,
    /// Khung thu -> số thứ tự lúc gửi.
    sent_at: Vec<usize>,
    /// Số thứ tự -> khung thu.
    frame_at: Vec<usize>,
    /// Trang đã phát tới đâu (tính bằng khung) tại thời điểm nào.
    clock: Option<(f64, f64)>,
    confirmed: Option<usize>,
    drained: bool,
    pub stats: PacerStats,
}

impl Pacer {
    /// `tail_frames`: phát thêm bao nhiêu khung sau âm cuối. `trail_ms`: trang cần nghe thêm bao lâu im lặng.
    pub fn new(tail_frames: usize, trail_ms: usize) -> Self {
        Self {
            pos: 0,
            least: 0.0,
            tail: tail_frames.max((trail_ms / FRAME_MS).saturating_sub(HANG)) as f64,
            quiet: SHORTEST_PAUSE, // im lặng trước câu đầu thì bỏ được ngay
            first: true,
            sent_at: Vec::new(),
            frame_at: Vec::new(),
            clock: None,
            confirmed: None,
            drained: false,
            stats: PacerStats {
                want: FIRST_WANT,
                ..PacerStats::default()
            },
        }
    }

    /// Trang vừa mở, chưa qua lượt nào: nó còn chạy mã khởi động nên đứng lâu hơn mọi lúc khác, mà chưa kịp học là mình bận
    /// cỡ nào. Giữ đệm dày nhất cho lượt này; chữ ra chậm hơn khoảng 0,1 giây, đổi lại không đứt từ.
    pub fn for_fresh_page(mut self) -> Self {
        self.least = THICKEST;
        self
    }

    pub fn pos(&self) -> usize {
        self.pos
    }

    /// Đã phát hết tiếng nói của lượt, có thể bấm dừng.
    pub fn drained(&self) -> bool {
        self.drained
    }

    /// Khung cần gửi lúc này; gọi tới khi hết. `now`: ms, từ một mốc bất kỳ nhưng cố định.
    pub fn next(&mut self, rec: &Recording, now: f64) -> Option<Send> {
        loop {
            let behind = rec.len() - self.pos;
            if behind == 0 {
                return None;
            }
            let lead = self.lead(now);
            // Tiếng chưa gửi cũng là đệm: trễ bao nhiêu là tính cả hai.
            let late = lead + behind as f64 * MS > self.want() + SLACK;
            if late && self.spare(rec, behind) {
                if behind > LEAD_IN {
                    self.skip();
                    continue;
                }
                return None; // để đệm trong trang vơi bớt; có tiếng là gửi ngay
            }
            if lead >= self.want() {
                return None;
            }
            return Some(self.send(rec, now, behind));
        }
    }

    /// Đang ở giữa khoảng lặng dài hơn mức cần, và chưa phải im lặng cuối lượt.
    fn spare(&self, rec: &Recording, behind: usize) -> bool {
        let enough = if behind > LATE {
            SHORTEST_PAUSE_WHEN_LATE
        } else {
            SHORTEST_PAUSE
        };
        let ending = rec.stopping() && self.pos >= rec.loud_end();
        self.quiet >= enough && !ending && rec.surely_quiet(self.pos, self.pos + LEAD_IN + 1)
    }

    fn skip(&mut self) {
        self.sent_at.truncate(self.pos); // sau khi tua lại thì ghi đè
        self.sent_at.push(self.frame_at.len());
        self.pos += 1;
        self.stats.skipped += 1;
    }

    fn send(&mut self, rec: &Recording, now: f64, behind: usize) -> Send {
        // Tiếng đang chờ đi thành nhiều tin riêng. Trang vừa mở có thể đứng ngay sau tin đầu, nên đừng để nó coi chỗ đó là đệm.
        let arrives_at_once = self.least < THICKEST;
        let send = Send {
            seq: self.frame_at.len(),
            frame: self.pos,
            first: std::mem::take(&mut self.first),
            waiting_ms: if arrives_at_once {
                (behind - 1) * FRAME_MS
            } else {
                0
            },
        };
        self.sent_at.truncate(self.pos);
        self.sent_at.push(send.seq);
        self.frame_at.push(send.frame);
        self.pos += 1;
        self.quiet = if rec.loud(send.frame, send.frame + 1) {
            0
        } else {
            self.quiet + 1
        };
        if send.first {
            let lead = (self.stats.want - send.waiting_ms as f64).max(THINNEST);
            self.clock = Some((send.seq as f64 - lead / MS, now));
        }
        send
    }

    fn want(&self) -> f64 {
        self.stats.want.max(self.least)
    }

    /// Trang đang có sẵn bao nhiêu ms chưa phát.
    fn lead(&self, now: f64) -> f64 {
        (self.frame_at.len() as f64 - self.played(now)) * MS
    }

    fn played(&self, now: f64) -> f64 {
        let sent = self.frame_at.len() as f64;
        self.clock
            .map_or(sent, |(played, at)| (played + (now - at) / MS).min(sent))
    }

    pub fn report(&mut self, p: Progress, rec: &Recording, now: f64) {
        if p.gaps > self.stats.gaps + self.stats.quiet_gaps {
            let at = self.frame_at.get(p.seq);
            if at.is_some_and(|i| rec.loud(i.saturating_sub(1), i + 1)) {
                self.stats.gaps += 1;
            } else {
                self.stats.quiet_gaps += 1;
            }
        }
        self.clock = Some((p.seq as f64 - p.lead / MS, now));
        self.confirmed = Some(p.seq);
        self.stats.want = p.want;
        let (lo, hi) = self.stats.lead.unwrap_or((p.lead, p.lead));
        self.stats.lead = Some((lo.min(p.lead), hi.max(p.lead)));
    }

    /// Cập nhật [`Self::drained`]; `true` khi vừa chuyển sang đã phát hết.
    pub fn check(&mut self, rec: &Recording, now: f64) -> bool {
        let newly = !self.drained && self.finished(rec, now);
        self.drained |= newly;
        newly
    }

    fn finished(&self, rec: &Recording, now: f64) -> bool {
        if !rec.stopping() {
            return false;
        }
        let mut end = rec.loud_end() + HANG;
        if rec.closed() {
            end = end.min(rec.len());
        }
        let Some(last) = end.checked_sub(1).and_then(|i| self.sent_at.get(i)) else {
            return false;
        };
        // Trang phải xác nhận đã xếp lịch khung cuối: nó có thể đang bận và khung đó còn nằm trong hàng chờ.
        self.pos >= end
            && self.confirmed.is_some_and(|c| c >= *last)
            && self.elapsed_since(now) - *last as f64 >= self.tail
    }

    /// Như `played`, nhưng chạy tiếp qua khung cuối: hết khung thì trang phát im lặng.
    fn elapsed_since(&self, now: f64) -> f64 {
        self.clock
            .map_or(0.0, |(played, at)| played + (now - at) / MS)
    }

    /// Trang vừa tự đóng micro. Tiếng phát ra quanh lúc đó có thể đã mất: lùi về chỗ nghỉ gần nhất.
    pub fn rewind(&mut self, rec: &Recording) {
        self.drained = false;
        self.first = true;
        self.clock = None;
        self.confirmed = None;
        let stop = self.pos.saturating_sub(50);
        while self.pos > stop && rec.loud(self.pos.saturating_sub(4), self.pos) {
            self.pos -= 1;
        }
        self.quiet = 0;
    }
}
