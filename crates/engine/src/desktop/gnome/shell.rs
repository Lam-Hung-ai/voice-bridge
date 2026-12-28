//! Đường tới tiện ích GNOME Shell. Một luồng riêng giữ kết nối D-Bus, để gọi được từ bất kỳ luồng nào của engine.

use super::super::{DesktopError, Result};
use futures_util::future::BoxFuture;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use zbus::Connection;

pub const NAME: &str = "io.github.lam_hung_ai.VoiceBridge.Shell";
/// Lâu hơn mọi việc tiện ích làm; quá thế thì gnome-shell đang kẹt.
const ANSWER: Duration = Duration::from_secs(5);

#[zbus::proxy(
    interface = "io.github.lam_hung_ai.VoiceBridge.Shell",
    default_service = "io.github.lam_hung_ai.VoiceBridge.Shell",
    default_path = "/io/github/lam_hung_ai/VoiceBridge/Shell"
)]
pub trait Helper {
    fn grab_talk_key(&self, accelerator: &str, release_keys: &[u32]) -> zbus::Result<bool>;
    fn release_keys(&self) -> zbus::Result<()>;
    fn hold_cancel(&self, hold: bool) -> zbus::Result<()>;
    fn focused_window(&self) -> zbus::Result<String>;
    fn locked(&self) -> zbus::Result<bool>;
    fn paste(&self, text: &str) -> zbus::Result<bool>;
    fn copy(&self, text: &str) -> zbus::Result<()>;
    /// Mã, tên ứng dụng, tiêu đề, tiến trình.
    fn windows(&self) -> zbus::Result<Vec<(String, String, String, u32)>>;
    fn expect_hidden(&self, host: &str, keep_drawing: bool) -> zbus::Result<()>;
    fn hide(&self, window: &str, keep_drawing: bool) -> zbus::Result<bool>;
    fn show(&self, window: &str) -> zbus::Result<bool>;
    fn close(&self, window: &str) -> zbus::Result<bool>;
    fn notify(&self, title: &str, body: &str, millis: u32) -> zbus::Result<()>;
    fn dismiss(&self) -> zbus::Result<()>;

    #[zbus(signal)]
    fn talk(&self, pressed: bool, monotonic_us: u64) -> zbus::Result<()>;
    #[zbus(signal)]
    fn cancel(&self, monotonic_us: u64) -> zbus::Result<()>;
}

type Job = Box<dyn FnOnce(Connection) -> BoxFuture<'static, ()> + Send>;

#[derive(Clone)]
pub struct Shell(UnboundedSender<Job>);

impl Default for Shell {
    fn default() -> Self {
        Self::start(None)
    }
}

impl Shell {
    /// `address`: bus của bài thử; bình thường là bus của phiên đăng nhập.
    pub fn start(address: Option<String>) -> Self {
        let (jobs, mut inbox) = unbounded_channel::<Job>();
        let serve = async move {
            let mut bus: Option<Connection> = None;
            while let Some(job) = inbox.recv().await {
                if bus.is_none() {
                    bus = connect(address.as_deref()).await;
                }
                // Không nối được thì bỏ việc đi: bên chờ thấy ngay là không có trả lời.
                if let Some(bus) = &bus {
                    tokio::spawn(job(bus.clone()));
                }
            }
        };
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build();
        let started = runtime.and_then(|runtime| {
            let thread = thread::Builder::new().name("gnome".into());
            thread.spawn(move || runtime.block_on(serve))
        });
        if let Err(e) = started {
            log::error!("không nói chuyện được với GNOME Shell: {e}");
        }
        Self(jobs)
    }

    /// Chạy một việc trên luồng của D-Bus, không đợi.
    pub fn run(&self, job: impl FnOnce(Connection) -> BoxFuture<'static, ()> + Send + 'static) {
        let _ = self.0.send(Box::new(job)); // luồng đã tắt thì ứng dụng đang tắt
    }

    /// Gọi một hàm của tiện ích và đợi trả lời.
    pub fn call<R: Send + 'static>(
        &self,
        ask: impl FnOnce(HelperProxy<'static>) -> BoxFuture<'static, zbus::Result<R>> + Send + 'static,
    ) -> Result<R> {
        let (reply, answer) = mpsc::sync_channel(1);
        self.run(move |bus| {
            Box::pin(async move {
                let answered = async { ask(HelperProxy::new(&bus).await?).await };
                let _ = reply.send(answered.await);
            })
        });
        match answer.recv_timeout(ANSWER) {
            Ok(Ok(answer)) => Ok(answer),
            Ok(Err(e)) => Err(DesktopError::Refused(format!("tiện ích GNOME: {e}"))),
            Err(_) => Err(DesktopError::Refused("tiện ích GNOME không trả lời".into())),
        }
    }
}

async fn connect(address: Option<&str>) -> Option<Connection> {
    let bus = async {
        match address {
            Some(address) => zbus::connection::Builder::address(address).build().await,
            None => Connection::session().await,
        }
    };
    bus.await
        .inspect_err(|e| log::warn!("không nối được D-Bus của phiên: {e}"))
        .ok()
}
