//! Mở ngầm, ẩn, hiện, đóng cửa sổ chat trên Windows và macOS. Khác Hyprland ở chỗ không dặn trước được: cửa sổ mới hiện ra và giành con
//! trỏ, rồi ta mới trả lại và ẩn nó đi.

use super::super::{ChatWindow, ChatWindows, DesktopError, Result, WindowId, start_browser};
use super::{Portable, lock};
use crate::chat_pages::host_in;
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::{self, sleep};
use std::time::{Duration, Instant};
use voice_bridge_native::chat_windows as native;
use voice_bridge_native::{AppWindow, Moment};

/// Trình duyệt đang tắt thì lần đầu mất vài giây.
const OPENING: Duration = Duration::from_secs(20);
/// Trình duyệt đang đứng thì đợi thêm tới chừng này. Lần đầu chạy trên một máy Mac mới, macOS đọc hết các menu
/// của trình duyệt, và Chrome đứng cả phút (đo trên máy của CI, xem docs/04).
const BUSY: Duration = Duration::from_secs(90);
/// Càng ngắn thì con trỏ rời ô đang gõ càng ít.
const LOOK_AGAIN: Duration = Duration::from_millis(5);
/// Trang có thể nhảy sang tên miền khác ngay khi mở (đòi đăng nhập). Quá chừng này mà chỉ có đúng một cửa sổ mới thì là nó.
const SETTLED_ELSEWHERE: Duration = Duration::from_secs(4);
/// Lúc này con trỏ rời chỗ cũ là do trình duyệt, chưa thể là người dùng tự chuyển.
const NOT_THE_USER: Duration = Duration::from_millis(800);
/// Trình duyệt vừa khởi động còn tự hiện lại cửa sổ và giành con trỏ thêm lần nữa, trên một giây sau khi ta đã ẩn nó.
const STILL_GRABBING: Duration = Duration::from_secs(8);
/// Vừa ẩn thì hệ thống chưa kịp ghi nhận.
const SETTLED: Duration = Duration::from_millis(300);
const GUARD_AGAIN: Duration = Duration::from_millis(25);
/// Windows cắt bớt phần giữa của tên quá dài, nên chỉ so được phần đầu của tên miền.
const KEPT_BY_WINDOWS: usize = 10;

fn shows(window: &AppWindow, host: &str) -> bool {
    if cfg!(windows) {
        let start: String = host.chars().take(KEPT_BY_WINDOWS).collect();
        window.page.contains(&format!(".{start}"))
    } else {
        host_in(&window.page) == host
    }
}

/// Cửa sổ vừa mở, trong các cửa sổ chưa có trước đó.
fn the_new_one<'a>(new: &'a [AppWindow], host: &str, waited: Duration) -> Option<&'a AppWindow> {
    let ours = new.iter().find(|window| shows(window, host));
    ours.or_else(|| match new {
        [only] if waited > SETTLED_ELSEWHERE => Some(only),
        _ => None,
    })
}

fn gone(window: &WindowId) -> DesktopError {
    DesktopError::Refused(format!("cửa sổ {window} không còn"))
}

fn done(done: bool, window: &WindowId) -> Result<()> {
    done.then_some(()).ok_or_else(|| gone(window))
}

/// Trình duyệt đang bận thì bỏ qua lệnh, nên phải nhắc lại tới khi nó nghe.
fn hide(window: &WindowId, needs_frames: bool) -> Result<()> {
    let begun = Instant::now();
    while !native::hide(window, needs_frames) {
        if !native::exists(window) || begun.elapsed() > BUSY {
            return Err(gone(window));
        }
        sleep(GUARD_AGAIN);
    }
    Ok(())
}

impl ChatWindows for Portable {
    /// Không có cách nào chắc ăn. macOS chỉ gửi được tới cả ứng dụng, tức là có thể vào nhầm chỗ người dùng đang gõ. Windows gửi được tới
    /// đúng cửa sổ, nhưng Chrome lúc nhận lúc không, tùy từng cửa sổ (đo trên máy của CI, xem docs/04).
    fn press_key(&self, _: &WindowId, _: &str) -> Result<()> {
        Err(DesktopError::Unsupported)
    }

    fn open_chat(&self, chat: &ChatWindow<'_>) -> Result<WindowId> {
        if chat.hidden && !native::ready() {
            // Không ẩn được thì đừng mở: cửa sổ chat sẽ nằm chắn trước mặt người dùng.
            let why = "chưa có quyền Trợ năng nên không ẩn được cửa sổ chat";
            return Err(DesktopError::Refused(why.into()));
        }
        let turn = self.openings.fetch_add(1, Ordering::Relaxed) + 1;
        let (program, host) = (&chat.browser.program, host_in(chat.url));
        let before: HashSet<WindowId> = native::ids(program);
        let user = native::front();
        start_browser(chat)?;
        let begun = Instant::now();
        let mut first_seen = None;
        let mut end = begun + OPENING;
        while Instant::now() < end {
            let mut windows = native::list(program);
            if windows.is_empty() && native::is_busy(program) {
                // Đang đứng thì chưa mở được gì: chỉ tính giờ từ lúc nó nghe lại.
                end = (Instant::now() + OPENING).min(begun + BUSY);
            }
            windows.retain(|window| !before.contains(&window.id));
            if !windows.is_empty() {
                first_seen = first_seen.or_else(|| Some(Instant::now()));
            }
            let waited = first_seen.map_or(Duration::ZERO, |seen| seen.elapsed());
            if let Some(window) = the_new_one(&windows, host, waited) {
                if chat.hidden {
                    self.tuck_away(&window.id, chat.needs_frames, user, turn)?;
                }
                return Ok(window.id.clone());
            }
            sleep(LOOK_AGAIN);
        }
        Err(DesktopError::Refused("không thấy cửa sổ mới".into()))
    }

    fn hide_chat(&self, window: &WindowId, needs_frames: bool) -> Result<()> {
        hide(window, needs_frames)
    }

    fn show_chat(&self, window: &WindowId) -> Result<()> {
        lock(&self.wanted).insert(window.clone()); // chính người dùng muốn xem, đừng giằng lại
        done(native::show(window), window)
    }

    fn is_open(&self, window: &WindowId) -> bool {
        native::exists(window)
    }

    fn close_chat(&self, window: &WindowId) -> Result<()> {
        lock(&self.wanted).remove(window);
        done(native::close(window), window)
    }

    fn release_hidden(&self) -> Result<()> {
        Ok(()) // không có gì phải dựng thêm để ẩn cửa sổ
    }
}

impl Portable {
    /// Trả con trỏ trước rồi mới ẩn: người dùng có thể đang gõ, hoặc đang giữ phím nói.
    fn tuck_away(
        &self,
        window: &WindowId,
        needs_frames: bool,
        user: Option<native::Front>,
        turn: u64,
    ) -> Result<()> {
        let openings = Arc::clone(&self.openings);
        let give_back = move |window: &str, just_opened: bool| {
            let moment = if openings.load(Ordering::Relaxed) != turn {
                Moment::AnotherIsOpening
            } else if just_opened {
                Moment::JustOpened
            } else {
                Moment::Later
            };
            let user = user.as_ref();
            user.is_some_and(|user| native::give_back(user, window, moment))
        };
        give_back(window, true);
        hide(window, needs_frames)?;
        let (wanted, window) = (Arc::clone(&self.wanted), window.clone());
        let guard = move || {
            let hidden = Instant::now();
            while hidden.elapsed() < STILL_GRABBING && !lock(&wanted).contains(&window) {
                let after = hidden.elapsed();
                let shown_again = after > SETTLED && !native::is_hidden(&window, needs_frames);
                // Hỏi mất một lúc, trong khi đó người dùng có thể vừa bấm xem trang.
                if shown_again && !lock(&wanted).contains(&window) {
                    native::hide(&window, needs_frames);
                    log::info!(
                        "trình duyệt tự hiện lại cửa sổ chat sau {} ms",
                        after.as_millis()
                    );
                }
                if give_back(&window, after < NOT_THE_USER) {
                    log::info!("trình duyệt giành con trỏ sau {} ms", after.as_millis());
                }
                sleep(GUARD_AGAIN);
            }
        };
        let started = thread::Builder::new()
            .name("chat focus".into())
            .spawn(guard);
        started
            .map(drop)
            .map_err(|e| DesktopError::Command("luồng canh con trỏ", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tên thật, đo ngày 27/12/2026 với Chrome và Edge trên máy Windows và macOS của CI. Windows cắt bớt phần giữa khi tên dài.
    #[test]
    fn a_window_is_recognised_by_what_the_system_says_about_it() {
        let window = |page: &str| AppWindow {
            id: "1".into(),
            page: page.into(),
        };
        let pages = if cfg!(windows) {
            [
                "Chrome.claude.ai_/new.Default",
                "MSEdge.gemini.googe.com_/app.tmpsqm4pebi.Default",
                "Chrome",
            ]
        } else {
            [
                "https://claude.ai/new",
                "https://gemini.google.com/app?hl=vi",
                "",
            ]
        }
        .map(window);
        for (host, found) in [("claude.ai", 0), ("gemini.google.com", 1)] {
            assert_eq!(
                the_new_one(&pages, host, Duration::ZERO),
                Some(&pages[found])
            );
        }
        assert_eq!(the_new_one(&pages, "grok.com", Duration::MAX), None);
        let redirected = &pages[1..2];
        assert_eq!(the_new_one(redirected, "grok.com", Duration::ZERO), None);
        let after_a_while = the_new_one(redirected, "grok.com", Duration::MAX);
        assert_eq!(after_a_while, Some(&pages[1]));
    }
}
