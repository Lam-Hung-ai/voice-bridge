//! Máy sắp ngủ (Linux, qua systemd-logind). Xin hoãn ngủ một chút để đóng micro và lấy nốt chữ: ngủ rồi thì mạng cũng mất.

use super::{Tell, UserEvent};
use futures_util::StreamExt;
use std::thread;
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::timeout;
use zbus::{Connection, OwnedFd, proxy};

/// Hệ thống mặc định chỉ chịu đợi 5 giây; quá thì nó cứ ngủ.
const LONGEST_DELAY: Duration = Duration::from_secs(4);

#[proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait Login {
    fn inhibit(&self, what: &str, who: &str, why: &str, mode: &str) -> zbus::Result<OwnedFd>;

    #[zbus(signal)]
    fn prepare_for_sleep(&self, start: bool) -> zbus::Result<()>;
}

/// Giữ việc "còn câu chưa có chữ" ở đây. Bỏ giá trị này đi thì coi như không còn việc gì.
pub struct Watch(watch::Sender<bool>);

impl Watch {
    /// Luồng riêng, vì đang nghe thì không được để việc khác của engine làm chậm: máy chỉ đợi vài giây.
    ///
    /// Không có logind thì vẫn chạy: lúc máy thức dậy lượt nói tự nhận ra là đã ngủ.
    pub fn start(tell: Tell) -> Self {
        let (busy, mut seen) = watch::channel(false);
        let started = thread::Builder::new().name("sleep".into()).spawn(move || {
            let listen = async {
                let bus = Connection::system().await?;
                delay_sleep(&bus, &tell, &mut seen).await
            };
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let listened = runtime
                .map_err(zbus::Error::from)
                .and_then(|runtime| runtime.block_on(listen));
            if let Err(e) = listened {
                log::warn!("không nghe được lúc máy sắp ngủ: {e}");
            }
        });
        if let Err(e) = started {
            log::warn!("không nghe được lúc máy sắp ngủ: {e}");
        }
        Self(busy)
    }

    pub fn busy(&self, busy: bool) {
        self.0.send_replace(busy);
    }
}

async fn delay_sleep(
    bus: &Connection,
    tell: &Tell,
    busy: &mut watch::Receiver<bool>,
) -> zbus::Result<()> {
    let login = LoginProxy::new(bus).await?;
    let delay = || login.inhibit("sleep", "Voice bridge", "Finishing a sentence", "delay");
    let mut sleeps = login.receive_prepare_for_sleep().await?;
    let mut delayed = Some(delay().await?);
    while let Some(signal) = sleeps.next().await {
        if !signal.args()?.start {
            delayed = Some(delay().await?); // vừa thức dậy, xin lại cho lần sau
            continue;
        }
        tell(UserEvent::Interrupted);
        // Hết giờ, hoặc engine đã tắt: đều cho ngủ.
        let _ = timeout(LONGEST_DELAY, busy.wait_for(|busy| !*busy)).await;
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
    use std::sync::Arc;
    use std::time::Instant;
    use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
    use tokio::task::spawn_blocking;
    use zbus::connection::Builder;

    const PATH: &str = "/org/freedesktop/login1";
    const LONG: Duration = Duration::from_secs(5);

    /// logind giả: mỗi lần có người xin hoãn thì đưa đầu đọc của ống ra, bên kia thôi hoãn là ống đóng.
    struct FakeLogin(UnboundedSender<std::os::fd::OwnedFd>);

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
            Builder::address(self.address.as_str())
        }
    }

    impl Drop for PrivateBus {
        fn drop(&mut self) {
            let _ = self.daemon.kill();
            let _ = self.daemon.wait();
        }
    }

    /// Máy được ngủ: bên kia đã đóng ống.
    async fn released(delay: &std::os::fd::OwnedFd, within: Duration) -> bool {
        let delay = delay.try_clone().unwrap();
        let hung_up = spawn_blocking(move || {
            let limit = Timespec::try_from(within).unwrap();
            let mut hung_up = [PollFd::new(&delay, PollFlags::empty())];
            poll(&mut hung_up, Some(&limit)).unwrap() > 0
        });
        hung_up.await.unwrap()
    }

    async fn next<T>(from: &mut UnboundedReceiver<T>, what: &str) -> T {
        let came = timeout(LONG, from.recv()).await;
        came.unwrap_or_else(|_| panic!("chờ mãi không thấy: {what}"))
            .unwrap()
    }

    #[tokio::test]
    async fn sleep_waits_for_the_sentence_but_not_for_long() {
        let bus = PrivateBus::start();
        let (asked, mut delays) = unbounded_channel();
        let login = bus
            .connect()
            .name("org.freedesktop.login1")
            .serve_at(PATH, FakeLogin(asked))
            .build()
            .await
            .unwrap();
        let sleep = async |start: bool| {
            let interface = "org.freedesktop.login1.Manager";
            let signal = "PrepareForSleep";
            let told = login.emit_signal(None::<&str>, PATH, interface, signal, &start);
            told.await.unwrap();
        };
        let (heard, mut events) = unbounded_channel();
        let tell: Tell = Arc::new(move |event| heard.send(event).unwrap());
        let (busy, mut seen) = watch::channel(false);
        let client = bus.connect().build().await.unwrap();
        tokio::spawn(async move { delay_sleep(&client, &tell, &mut seen).await });
        let watch = Watch(busy);

        let first = next(&mut delays, "xin hoãn ngủ").await;
        watch.busy(true);
        sleep(true).await;
        let event = next(&mut events, "báo máy sắp ngủ").await;
        assert_eq!(event, UserEvent::Interrupted);
        let brief = Duration::from_millis(300);
        assert!(
            !released(&first, brief).await,
            "còn câu chưa có chữ thì xin máy đợi"
        );
        watch.busy(false);
        assert!(released(&first, LONG).await, "xong việc thì cho ngủ ngay");
        sleep(false).await;
        let second = next(&mut delays, "thức dậy thì xin lại cho lần sau").await;

        sleep(true).await; // lần này không có việc gì dở
        let begun = Instant::now();
        assert!(released(&second, LONG).await);
        assert!(
            begun.elapsed() < Duration::from_secs(1),
            "rảnh thì không làm máy ngủ chậm"
        );
    }
}
