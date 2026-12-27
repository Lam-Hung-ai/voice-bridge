//! Máy sắp ngủ (Linux, qua systemd-logind). Xin hoãn ngủ một chút để đóng micro và lấy nốt chữ: ngủ rồi thì mạng cũng mất.

use super::{Tell, UserEvent};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;
use std::time::Duration;
use zbus::blocking::Connection;
use zbus::proxy;
use zbus::zvariant::OwnedFd;

/// Hệ thống mặc định chỉ chịu đợi 5 giây; quá thì nó cứ ngủ.
const LONGEST_DELAY: Duration = Duration::from_secs(4);

#[proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1",
    gen_async = false
)]
trait Login {
    fn inhibit(&self, what: &str, who: &str, why: &str, mode: &str) -> zbus::Result<OwnedFd>;

    #[zbus(signal)]
    fn prepare_for_sleep(&self, start: bool) -> zbus::Result<()>;
}

#[derive(Default)]
struct Work {
    busy: Mutex<bool>,
    changed: Condvar,
}

pub struct Watch(Arc<Work>);

impl Watch {
    /// Không có logind thì vẫn chạy: lúc máy thức dậy lượt nói tự nhận ra là đã ngủ.
    pub fn start(tell: Tell) -> Self {
        let work = Arc::new(Work::default());
        let inside = Arc::clone(&work);
        let started = thread::Builder::new().name("sleep".into()).spawn(move || {
            let watched = Connection::system().and_then(|bus| watch(&bus, &tell, &inside));
            if let Err(e) = watched {
                log::warn!("không nghe được lúc máy sắp ngủ: {e}");
            }
        });
        if let Err(e) = started {
            log::warn!("không nghe được lúc máy sắp ngủ: {e}");
        }
        Self(work)
    }

    pub fn busy(&self, busy: bool) {
        *self.0.busy.lock().unwrap_or_else(PoisonError::into_inner) = busy;
        self.0.changed.notify_all();
    }
}

fn watch(bus: &Connection, tell: &Tell, work: &Work) -> zbus::Result<()> {
    let login = LoginProxy::new(bus)?;
    let delay = || login.inhibit("sleep", "Voice bridge", "Finishing a sentence", "delay");
    let mut delayed = Some(delay()?);
    for signal in login.receive_prepare_for_sleep()? {
        if !signal.args()?.start {
            delayed = Some(delay()?); // vừa thức dậy, xin lại cho lần sau
            continue;
        }
        tell(UserEvent::Interrupted);
        let busy = work.busy.lock().unwrap_or_else(PoisonError::into_inner);
        let waited = work
            .changed
            .wait_timeout_while(busy, LONGEST_DELAY, |busy| *busy);
        drop(waited);
        drop(delayed.take()); // đóng là cho phép ngủ
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    use rustix::pipe::pipe;
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::time::Instant;
    use zbus::blocking::connection::Builder;

    const PATH: &str = "/org/freedesktop/login1";
    const LONG: Duration = Duration::from_secs(5);

    /// logind giả: mỗi lần có người xin hoãn thì đưa đầu đọc của ống ra, bên kia thôi hoãn là ống đóng.
    struct FakeLogin(Sender<std::os::fd::OwnedFd>);

    #[zbus::interface(name = "org.freedesktop.login1.Manager")]
    impl FakeLogin {
        fn inhibit(&self, what: &str, _who: &str, _why: &str, mode: &str) -> OwnedFd {
            assert_eq!((what, mode), ("sleep", "delay"));
            let (reader, writer) = pipe().unwrap();
            self.0.send(reader).unwrap();
            writer.into()
        }
    }

    struct PrivateBus {
        daemon: Child,
        address: String,
    }

    impl PrivateBus {
        fn start() -> Self {
            let mut daemon = Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--print-address"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("cần dbus-daemon");
            let mut address = String::new();
            let out = daemon.stdout.take().unwrap();
            BufReader::new(out).read_line(&mut address).unwrap();
            let address = address.trim().to_owned();
            Self { daemon, address }
        }

        fn connect(&self) -> Builder<'_> {
            Builder::address(self.address.as_str()).unwrap()
        }
    }

    impl Drop for PrivateBus {
        fn drop(&mut self) {
            let _ = self.daemon.kill();
            let _ = self.daemon.wait();
        }
    }

    /// Máy được ngủ: bên kia đã đóng ống.
    fn released(delay: &std::os::fd::OwnedFd, within: Duration) -> bool {
        let limit = Timespec::try_from(within).unwrap();
        let mut hung_up = [PollFd::new(delay, PollFlags::empty())];
        poll(&mut hung_up, Some(&limit)).unwrap() > 0
    }

    #[test]
    fn sleep_waits_for_the_sentence_but_not_for_long() {
        let bus = PrivateBus::start();
        let (asked, delays) = channel();
        let login = bus
            .connect()
            .name("org.freedesktop.login1")
            .unwrap()
            .serve_at(PATH, FakeLogin(asked))
            .unwrap()
            .build()
            .unwrap();
        let sleep = |start: bool| {
            let interface = "org.freedesktop.login1.Manager";
            login
                .emit_signal(None::<&str>, PATH, interface, "PrepareForSleep", &start)
                .unwrap();
        };
        let (heard, events): (_, Receiver<UserEvent>) = channel();
        let tell: Tell = Arc::new(move |event| heard.send(event).unwrap());
        let work = Arc::new(Work::default());
        let (inside, client) = (Arc::clone(&work), bus.connect().build().unwrap());
        thread::spawn(move || watch(&client, &tell, &inside));
        let watch = Watch(work);

        let first = delays.recv_timeout(LONG).unwrap();
        thread::sleep(Duration::from_millis(200)); // đợi nó đăng ký nghe tín hiệu
        watch.busy(true);
        sleep(true);
        assert_eq!(events.recv_timeout(LONG), Ok(UserEvent::Interrupted));
        let brief = Duration::from_millis(300);
        assert!(
            !released(&first, brief),
            "còn câu chưa có chữ thì xin máy đợi"
        );
        watch.busy(false);
        assert!(released(&first, LONG), "xong việc thì cho ngủ ngay");
        sleep(false);
        let second = delays
            .recv_timeout(LONG)
            .expect("thức dậy thì xin lại cho lần sau");

        sleep(true); // lần này không có việc gì dở
        let begun = Instant::now();
        assert!(released(&second, LONG));
        assert!(
            begun.elapsed() < Duration::from_secs(1),
            "rảnh thì không làm máy ngủ chậm"
        );
    }
}
