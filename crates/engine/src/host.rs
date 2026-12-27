//! Engine chạy bên trong một chương trình khác (ứng dụng desktop), trên thread riêng để giao diện bận cũng không làm trễ lượt nói.
//!
//! Đang có engine khác (`vbctl serve`) thì dùng cái đó, và thay chỗ khi nó tắt.

use crate::chat_pages::ChatPages;
use crate::client::{Client, ClientError};
use crate::config::Config;
use crate::desktop;
use crate::server::{ServeError, Server};
use crate::state::EngineView;
use crate::turn::Fail;
use std::convert::Infallible;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use tokio::sync::{oneshot, watch};
use tokio::time::sleep;
use voice_bridge_core::error_code::ErrorCode;

/// Bao lâu thử lại một lần khi chỗ của engine đang bị chiếm.
const RETRY: Duration = Duration::from_secs(1);
const RECONNECT: Duration = Duration::from_millis(200);
/// Tắt ứng dụng thì đợi engine dọn dẹp tối đa chừng này.
const STOP_LIMIT: Duration = Duration::from_secs(3);

pub struct EngineHost {
    stop: oneshot::Sender<()>,
    thread: JoinHandle<()>,
}

impl EngineHost {
    pub fn start(config: Config) -> io::Result<(Self, watch::Receiver<EngineView>)> {
        let (stop, stopped) = oneshot::channel();
        let (view, views) = watch::channel(EngineView::Starting);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let thread = thread::Builder::new()
            .name("engine".into())
            .spawn(move || {
                let life = async {
                    let client = Client::new(config.endpoint.clone());
                    tokio::select! {
                        () = keep_running(&config, stopped, &view) => {}
                        never = follow(&client, &view) => match never {},
                    }
                };
                // Engine hỏng thì giao diện phải biết, đừng để nó báo "đang nghe" mãi.
                if catch_unwind(AssertUnwindSafe(|| runtime.block_on(life))).is_err() {
                    log::error!("engine dừng vì lỗi bên trong");
                    stopped_with(&view, ErrorCode::Internal);
                }
            })?;
        Ok((Self { stop, thread }, views))
    }

    /// Đóng micro và các cửa sổ chat rồi mới trả về. Engine của chương trình khác thì để yên.
    pub fn stop(self) {
        let _ = self.stop.send(()); // thread đã tự dừng thì không còn gì để tắt
        let end = Instant::now() + STOP_LIMIT;
        while !self.thread.is_finished() {
            if Instant::now() > end {
                return log::warn!("engine chưa dọn xong, vẫn tắt");
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

async fn keep_running(
    config: &Config,
    mut stopped: oneshot::Receiver<()>,
    view: &watch::Sender<EngineView>,
) {
    let mut last_reason = String::new();
    loop {
        match Server::bind(config.up_to_date()).await {
            Ok(server) => {
                // Bên gọi biến mất cũng là phải tắt.
                server.run(async { drop(stopped.await) }).await;
                let pages = ChatPages::new(desktop::detect(), config);
                match pages.close_all() {
                    // Hệ này chưa mở được cửa sổ chat, nên cũng không có gì để đóng.
                    Err(e) if e.code == ErrorCode::Unsupported => {}
                    Err(e) => log::warn!("chưa đóng hết cửa sổ chat: {e}"),
                    Ok(_) => {}
                }
                return;
            }
            Err(e) => {
                let reason = e.to_string();
                if reason != last_reason {
                    log::info!("chưa chạy engine riêng: {reason}");
                    last_reason = reason;
                }
                if !matches!(e, ServeError::AlreadyRunning) {
                    stopped_with(view, e.code());
                }
            }
        }
        tokio::select! {
            _ = &mut stopped => return,
            () = sleep(RETRY) => {}
        }
    }
}

/// Luôn đọc trạng thái qua socket, để engine riêng và `vbctl serve` cho kết quả như nhau.
async fn follow(client: &Client, view: &watch::Sender<EngineView>) -> Infallible {
    loop {
        match read_states(client, view).await {
            Ok(()) => set(view, EngineView::Starting), // engine vừa tắt
            Err(ClientError::NotRunning(_)) => {}      // `keep_running` biết lý do
            Err(e) => stopped_with(view, Fail::from(e).code),
        }
        sleep(RECONNECT).await;
    }
}

async fn read_states(client: &Client, view: &watch::Sender<EngineView>) -> Result<(), ClientError> {
    let mut states = client.watch().await?;
    while let Some(state) = states.next().await? {
        let state = Box::new(state);
        set(view, EngineView::Running { state });
    }
    Ok(())
}

fn stopped_with(view: &watch::Sender<EngineView>, code: ErrorCode) {
    let code = code.as_str().to_owned();
    set(view, EngineView::Stopped { code });
}

/// Không đổi gì thì không đánh thức ai.
fn set(view: &watch::Sender<EngineView>, new: EngineView) {
    view.send_if_modified(|old| {
        let changed = *old != new;
        *old = new;
        changed
    });
}
