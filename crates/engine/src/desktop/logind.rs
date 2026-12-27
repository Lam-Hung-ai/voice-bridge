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
            if let Err(e) = watch(&tell, &inside) {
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

fn watch(tell: &Tell, work: &Work) -> zbus::Result<()> {
    let login = LoginProxy::new(&Connection::system()?)?;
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
