//! Khi nào được trả lại clipboard cũ sau khi dán.
//!
//! Gửi phím dán xong thì ứng dụng đích chưa đọc gì cả: nó đọc khi nào rảnh. Trả lại sớm là nó dán ra nội dung cũ, nên chỉ trả lại
//! sau khi hệ điều hành báo đã có người đọc. Không ai đọc thì không trả lại: chữ vừa nói đang không nằm ở đâu khác.
//! Cách nghĩ theo `paste_tx` của Handy (docs/09, mục 8).

use std::time::Duration;

/// Tính từ một mốc cố định do bên gọi chọn.
pub type Time = Duration;

/// Đã đọc từ hai lần trở lên: lần sau là lần đọc thật.
const QUIET: Duration = Duration::from_millis(200);
/// Mới đọc một lần thì có thể chỉ là dò. Chromium dò ngay khi thấy phím dán, rồi trang của nó rảnh mới đọc thật: đo được 4 ms và
/// sau hơn 1,5 giây khi trang đang bận.
pub const MAYBE_A_PROBE: Duration = Duration::from_secs(2);
/// Lâu chừng này chưa ai đọc thì coi như không có ô nào nhận chữ.
pub const UNREAD: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Default)]
pub struct PasteWatch {
    /// Lúc gửi phím dán. Ai đọc trước đó là trình quản lý clipboard, không phải ứng dụng đích.
    key_sent: Option<Time>,
    last_read: Option<Time>,
    reads: usize,
}

impl PasteWatch {
    /// Gọi ngay **trước** khi gửi: ứng dụng nhanh thì đọc trước cả khi phím nhả.
    pub fn key_sent(&mut self, now: Time) {
        self.key_sent = Some(now);
    }

    pub fn read(&mut self, now: Time) {
        if self.key_sent.is_some_and(|sent| now >= sent) {
            self.last_read = Some(now);
            self.reads += 1;
        }
    }

    pub fn was_read(&self) -> bool {
        self.last_read.is_some()
    }

    /// Lúc trả lại được, nếu từ giờ tới đó không ai đọc thêm. `None`: chưa ai đọc.
    pub fn restore_at(&self) -> Option<Time> {
        let wait = if self.reads > 1 { QUIET } else { MAYBE_A_PROBE };
        self.last_read.map(|read| read + wait)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_clipboard_waits_for_the_reader() {
        let at = Duration::from_millis;
        let mut p = PasteWatch::default();
        p.read(at(1)); // trình quản lý clipboard, đọc ngay khi thấy clipboard đổi
        p.key_sent(at(5));
        assert!(!p.was_read());
        assert_eq!(p.restore_at(), None, "chưa ai đọc thì không trả lại");
        p.read(at(9)); // Chromium dò
        assert!(p.was_read());
        assert_eq!(p.restore_at(), Some(at(2009)), "có thể còn một lần đọc nữa");
        p.read(at(1500)); // trang rảnh rồi, đọc thật
        assert_eq!(p.restore_at(), Some(at(1700)));
        p.read(at(1650));
        assert_eq!(p.restore_at(), Some(at(1850)), "đọc thêm thì đợi thêm");
    }
}
