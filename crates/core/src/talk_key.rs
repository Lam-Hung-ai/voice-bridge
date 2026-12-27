//! Phím nói: từ các lần nhấn và nhả suy ra lúc nào bắt đầu nghe, dừng, bỏ. Quyết định sản phẩm: docs/08, mục 5.
//!
//! Mọi thời điểm là lúc phím thật sự đổi, tính từ một mốc cố định do bên gọi chọn. Nhấn và nhả tới trễ, hay nhả tới trước nhấn,
//! cũng không được làm micro mở mãi.

use std::time::Duration;

pub type Time = Duration;

/// Giữ ngắn hơn chừng này là một lần chạm.
pub const HOLD: Duration = Duration::from_millis(300);
/// Lần chạm thứ hai tới trong khoảng này, tính từ lúc nhấn lần đầu, thì là nói rảnh tay.
pub const SECOND_TAP: Duration = Duration::from_millis(500);
/// Phím rung: nhấn lại sát ngay sau khi nhả không phải do người dùng.
const BOUNCE: Duration = Duration::from_millis(30);
/// Nhả xong đợi chừng này rồi mới tin là đã nhả. Trong lúc đợi vẫn thu, nên không mất tiếng.
const RELEASE_GRACE: Duration = Duration::from_millis(50);
/// Lệnh nhả tới trước lệnh nhấn trong khoảng này là cùng một lần chạm quá nhanh.
const OUT_OF_ORDER: Duration = Duration::from_millis(150);
/// Giữ phím thì có hệ điều hành báo nhấn lặp lại. Im lâu hơn chừng này mà lại nhấn thì là lần nhả đã bị mất.
const REPEAT: Duration = Duration::from_millis(1200);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Press,
    Release,
    /// `Esc` hoặc nút ✕.
    Cancel,
    /// Nút ✓: dừng và lấy chữ.
    Finish,
    /// Một lệnh cho cả hai việc: chưa nghe thì nghe rảnh tay, đang nghe thì dừng.
    Toggle,
    /// Mất nguồn phím, khóa màn hình, máy sắp ngủ: không trông vào lần nhả được nữa.
    Interrupted,
    /// Lượt tự hết: micro hỏng, hoặc quá thời gian.
    TurnEnded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start,
    /// Dừng thu và lấy chữ. `at` là lúc người dùng thật sự muốn dừng, có thể sớm hơn bây giờ một chút.
    Stop {
        at: Time,
    },
    /// Chỉ chạm một lần: bỏ, coi như chưa có gì.
    Discard,
    /// Người dùng hủy: bỏ, nhưng còn hoàn tác được.
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum State {
    #[default]
    Idle,
    /// Phím đang được giữ từ lúc `since`. `second`: đây là lần chạm thứ hai.
    Down {
        since: Time,
        second: bool,
    },
    /// Vừa nhả lúc `up`, đợi xem có phải phím rung không.
    LettingGo {
        since: Time,
        second: bool,
        up: Time,
    },
    /// Đã chạm một lần, đợi lần thứ hai. Micro vẫn mở.
    BetweenTaps {
        until: Time,
    },
    HandsFree,
}

#[derive(Debug, Default)]
pub struct TalkKey {
    state: State,
    /// Phím đang được giữ, theo những gì đã nghe.
    down: bool,
    last_press: Option<Time>,
    last_release: Option<Time>,
    /// Lần nhả không có lần nhấn nào đi trước.
    stray_release: Option<Time>,
}

impl TalkKey {
    /// Micro phải đang mở.
    pub fn recording(&self) -> bool {
        self.state != State::Idle
    }

    pub fn hands_free(&self) -> bool {
        self.state == State::HandsFree
    }

    /// Lúc phải gọi [`Self::tick`], dù không có gì tới.
    pub fn deadline(&self) -> Option<Time> {
        match self.state {
            State::LettingGo { up, .. } => Some(up + RELEASE_GRACE),
            State::BetweenTaps { until } => Some(until),
            State::Idle | State::Down { .. } | State::HandsFree => None,
        }
    }

    /// Việc phải làm, theo đúng thứ tự.
    pub fn on(&mut self, input: Input, now: Time) -> Vec<Action> {
        let mut actions: Vec<Action> = self.tick(now).into_iter().collect();
        actions.extend(match input {
            Input::Press => self.press(now),
            Input::Release => self.release(now),
            Input::Cancel => self.leave(Action::Cancel),
            Input::Finish => self.leave(Action::Stop { at: now }),
            Input::Toggle if self.recording() => self.leave(Action::Stop { at: now }),
            Input::Toggle => {
                self.state = State::HandsFree;
                Some(Action::Start)
            }
            Input::Interrupted if matches!(self.state, State::BetweenTaps { .. }) => {
                self.leave(Action::Discard)
            }
            Input::Interrupted => self.leave(Action::Stop { at: now }),
            Input::TurnEnded => {
                self.state = State::Idle;
                None
            }
        });
        actions
    }

    /// Xét những gì đã tới hạn.
    pub fn tick(&mut self, now: Time) -> Option<Action> {
        if self.deadline().is_none_or(|d| now < d) {
            return None;
        }
        match self.state {
            State::LettingGo { since, up, .. } if up.saturating_sub(since) >= HOLD => {
                self.leave(Action::Stop { at: up })
            }
            State::LettingGo { second: true, .. } => {
                self.state = State::HandsFree;
                None
            }
            State::LettingGo { since, .. } => {
                let until = since + SECOND_TAP;
                self.state = State::BetweenTaps { until };
                self.tick(now) // có thể đã quá cả hạn này
            }
            State::BetweenTaps { .. } => self.leave(Action::Discard),
            State::Idle | State::Down { .. } | State::HandsFree => None,
        }
    }

    /// Hết lượt.
    fn leave(&mut self, action: Action) -> Option<Action> {
        let was_recording = self.recording();
        self.state = State::Idle;
        was_recording.then_some(action)
    }

    fn press(&mut self, now: Time) -> Option<Action> {
        let within = |t: Option<Time>, d: Duration| t.is_some_and(|t| now.saturating_sub(t) < d);
        let repeated = self.down && within(self.last_press, REPEAT);
        let bounced = within(self.last_release, BOUNCE);
        let released_already = within(self.stray_release.take(), OUT_OF_ORDER);
        self.down = !released_already;
        self.last_press = Some(now);
        let action = match self.state {
            State::LettingGo { since, second, .. } => {
                self.state = State::Down { since, second };
                None
            }
            State::Down { .. } => None,
            _ if repeated || bounced => None,
            State::HandsFree => self.leave(Action::Stop { at: now }),
            State::BetweenTaps { .. } => {
                self.state = State::Down {
                    since: now,
                    second: true,
                };
                None
            }
            State::Idle => {
                self.state = State::Down {
                    since: now,
                    second: false,
                };
                Some(Action::Start)
            }
        };
        if released_already && let State::Down { since, second } = self.state {
            self.state = State::LettingGo {
                since,
                second,
                up: now,
            };
        }
        action
    }

    fn release(&mut self, now: Time) -> Option<Action> {
        if !self.down {
            self.stray_release = Some(now);
            return None;
        }
        self.down = false;
        self.last_release = Some(now);
        if let State::Down { since, second } = self.state {
            self.state = State::LettingGo {
                since,
                second,
                up: now,
            };
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::Action::{Cancel, Discard, Start};
    use super::*;

    fn at(ms: u64) -> Time {
        Duration::from_millis(ms)
    }

    fn stop(ms: u64) -> Action {
        Action::Stop { at: at(ms) }
    }

    /// Chạy một chuỗi, gọi `tick` đúng hạn như vòng lặp thật; trả về việc phải làm kèm thời điểm.
    fn play(key: &mut TalkKey, inputs: &[(u64, Input)], until: u64) -> Vec<(u64, Action)> {
        let mut done = Vec::new();
        let run_until = |key: &mut TalkKey, end: Time, done: &mut Vec<(u64, Action)>| {
            while let Some(due) = key.deadline().filter(|d| *d < end) {
                let action = key.tick(due);
                done.extend(action.map(|a| (due.as_millis() as u64, a)));
            }
        };
        for (ms, input) in inputs {
            run_until(key, at(*ms), &mut done);
            done.extend(key.on(*input, at(*ms)).into_iter().map(|a| (*ms, a)));
        }
        run_until(key, at(until), &mut done);
        done
    }

    fn played(inputs: &[(u64, Input)]) -> Vec<(u64, Action)> {
        play(&mut TalkKey::default(), inputs, 100_000)
    }

    const P: Input = Input::Press;
    const R: Input = Input::Release;

    #[test]
    fn hold_speak_release() {
        let done = played(&[(1000, P), (3000, R)]);
        assert_eq!(
            done,
            [(1000, Start), (3050, stop(3000))],
            "dừng tính từ lúc nhả"
        );
        assert_eq!(played(&[(0, P), (300, R)]), [(0, Start), (350, stop(300))]);
    }

    #[test]
    fn a_single_tap_is_dropped() {
        for up in [0, 1, 100, 299] {
            let done = played(&[(1000, P), (1000 + up, R)]);
            assert_eq!(done, [(1000, Start), (1500, Discard)], "{up}");
        }
    }

    #[test]
    fn two_taps_talk_hands_free_until_the_next_press() {
        let mut key = TalkKey::default();
        let taps = [(0, P), (100, R), (300, P), (380, R)];
        assert_eq!(play(&mut key, &taps, 60_000), [(0, Start)]);
        assert!(key.hands_free());
        let end = [(60_000, P), (60_400, R)];
        assert_eq!(play(&mut key, &end, 70_000), [(60_000, stop(60_000))]);
        assert!(!key.recording(), "lần nhả của cú dừng không bắt đầu gì mới");
        let next = play(&mut key, &[(70_000, P), (71_000, R)], 80_000);
        assert_eq!(next, [(70_000, Start), (71_050, stop(71_000))]);
    }

    /// Lỡ quệt phím rồi mới giữ để nói: đừng bắt người dùng chạm thêm lần nữa để dừng.
    #[test]
    fn a_tap_then_a_hold_is_one_held_turn() {
        let done = played(&[(0, P), (100, R), (400, P), (3000, R)]);
        assert_eq!(done, [(0, Start), (3050, stop(3000))]);
    }

    #[test]
    fn taps_too_far_apart_are_two_single_taps() {
        let done = played(&[(0, P), (100, R), (501, P), (600, R)]);
        let both = [(0, Start), (500, Discard), (501, Start), (1001, Discard)];
        assert_eq!(done, both);
    }

    #[test]
    fn a_shaky_key_is_one_press() {
        let shaky = [(0, P), (900, R), (910, P), (912, R), (940, P), (2000, R)];
        assert_eq!(played(&shaky), [(0, Start), (2050, stop(2000))]);
        // Rung ở cú chạm để dừng: không được mở lại micro.
        let mut key = TalkKey::default();
        play(&mut key, &[(0, Input::Toggle)], 1000);
        let end = [(1000, P), (1100, R), (1110, P), (1115, R)];
        assert_eq!(play(&mut key, &end, 5000), [(1000, stop(1000))]);
    }

    /// Hai tiến trình `vbctl` chạy gần như cùng lúc: nhả có thể tới trước nhấn (L-01).
    #[test]
    fn a_release_before_its_press_is_still_a_tap() {
        assert_eq!(played(&[(0, R), (5, P)]), [(5, Start), (505, Discard)]);
        let mut key = TalkKey::default();
        let taps = [(0, R), (5, P), (200, R), (205, P)];
        assert_eq!(play(&mut key, &taps, 5000), [(5, Start)]);
        assert!(key.hands_free(), "chạm hai lần mà cả hai đều ngược thứ tự");
        assert_eq!(
            play(&mut key, &[(9000, R), (9005, P)], 9900),
            [(9005, stop(9005))]
        );
        let later = played(&[(0, R), (151, P), (1000, R)]);
        assert_eq!(
            later,
            [(151, Start), (1050, stop(1000))],
            "nhả lạc từ lâu thì không tính"
        );
    }

    #[test]
    fn a_key_that_repeats_while_held_does_not_restart() {
        let held: Vec<_> = (0..40).map(|n| (n * 30, P)).collect();
        assert_eq!(played(&held), [(0, Start)]);
        // Hủy trong lúc còn giữ phím: các lần lặp sau đó không được mở lại micro.
        let mut inputs = vec![(0, P), (500, P), (510, Input::Cancel)];
        inputs.extend((18..60).map(|n| (n * 30, P)));
        inputs.push((1800, R));
        assert_eq!(played(&inputs), [(0, Start), (510, Cancel)]);
    }

    #[test]
    fn a_lost_release_does_not_block_the_key_forever() {
        let mut key = TalkKey::default();
        play(&mut key, &[(0, P), (500, Input::Interrupted)], 5000);
        let done = play(&mut key, &[(5000, P), (6000, R)], 9000);
        assert_eq!(done, [(5000, Start), (6050, stop(6000))]);
    }

    #[test]
    fn losing_the_key_or_the_screen_ends_the_turn_but_keeps_the_words() {
        let i = Input::Interrupted;
        assert_eq!(
            played(&[(0, P), (2000, i)]),
            [(0, Start), (2000, stop(2000))]
        );
        let hands_free = [(0, Input::Toggle), (2000, i), (2100, i)];
        assert_eq!(played(&hands_free), [(0, Start), (2000, stop(2000))]);
        let one_tap = [(0, P), (100, R), (200, i)];
        assert_eq!(played(&one_tap), [(0, Start), (200, Discard)]);
        assert_eq!(played(&[(0, i)]), []);
    }

    #[test]
    fn buttons_and_a_turn_that_ends_by_itself() {
        use Input::{Finish, Toggle, TurnEnded};
        assert_eq!(
            played(&[(0, P), (50, Input::Cancel)]),
            [(0, Start), (50, Cancel)]
        );
        assert_eq!(
            played(&[(0, Toggle), (900, Finish)]),
            [(0, Start), (900, stop(900))]
        );
        assert_eq!(
            played(&[(0, Toggle), (900, Toggle)]),
            [(0, Start), (900, stop(900))]
        );
        assert_eq!(played(&[(0, P), (900, TurnEnded), (950, R)]), [(0, Start)]);
        for idle in [Input::Cancel, Finish, TurnEnded, R] {
            assert_eq!(played(&[(0, idle)]), []);
        }
    }

    /// Vòng lặp bận nên gọi trễ: kết quả phải như khi gọi đúng hạn, vì giờ tính theo lúc phím đổi.
    #[test]
    fn being_called_late_changes_nothing() {
        let mut key = TalkKey::default();
        assert_eq!(key.on(P, at(0)), [Start]);
        assert_eq!(key.on(R, at(100)), []);
        assert_eq!(key.on(P, at(4000)), [Discard, Start]);
        assert_eq!(key.on(R, at(5000)), []);
        assert_eq!(key.on(P, at(9000)), [stop(5000), Start]);
    }

    /// Mọi chuỗi 5 sự kiện với 4 khoảng cách: mỗi `Start` có đúng một lần kết thúc trước `Start` sau, việc phải làm khớp với
    /// [`TalkKey::recording`], và khi phím đã nhả thì micro chỉ còn mở nếu đang nói rảnh tay.
    #[test]
    fn no_sequence_leaves_the_microphone_open() {
        const INPUTS: [Input; 5] = [P, R, Input::Cancel, Input::Finish, Input::Interrupted];
        const GAPS: [u64; 4] = [10, 60, 350, 1300];
        const LENGTH: u32 = 5;
        let choices = INPUTS.len() * GAPS.len();
        for n in 0..choices.pow(LENGTH) {
            let (mut n, mut ms) = (n, 0);
            let mut inputs = [(0, P); LENGTH as usize];
            for slot in &mut inputs {
                ms += GAPS[n % GAPS.len()];
                *slot = (ms, INPUTS[n / GAPS.len() % INPUTS.len()]);
                n /= choices;
            }
            let mut key = TalkKey::default();
            let done = play(&mut key, &inputs, 100_000);
            let mut open = false;
            for (_, action) in &done {
                let starts = *action == Start;
                assert_ne!(open, starts, "{inputs:?} {done:?}");
                open = starts;
            }
            assert_eq!(open, key.recording(), "{inputs:?}");
            assert!(!open || key.down || key.hands_free(), "{inputs:?}");
        }
    }
}
