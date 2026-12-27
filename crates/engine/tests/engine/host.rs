//! Engine chạy trong ứng dụng: tự chạy, nhường engine đang có, thay chỗ khi nó tắt, và nói được vì sao chưa chạy.

use crate::bench::Bench;
use std::time::Duration;
use tokio::sync::{oneshot, watch};
use tokio::task::{LocalSet, spawn_local};
use tokio::time::timeout;
use voice_bridge_engine::client::{ClientError, watch as connect};
use voice_bridge_engine::host::EngineHost;
use voice_bridge_engine::serve;
use voice_bridge_engine::state::EngineView;

async fn until(views: &mut watch::Receiver<EngineView>, wanted: impl Fn(&EngineView) -> bool) {
    let found = views.wait_for(wanted);
    timeout(Duration::from_secs(10), found)
        .await
        .unwrap()
        .unwrap();
}

/// Socket mở cho người khác thì ai cũng ra lệnh nghe micro được.
#[cfg(unix)]
#[tokio::test]
async fn only_the_owner_can_reach_it() {
    use std::os::unix::fs::PermissionsExt;
    let bench = Bench::new().await;
    let test = async {
        drop(bench.watch().await);
        let socket = std::fs::metadata(&bench.config.endpoint).unwrap();
        assert_eq!(socket.permissions().mode() & 0o777, 0o600);
    };
    LocalSet::new().run_until(bench.with_engine(test)).await;
}

fn running(view: &EngineView) -> bool {
    matches!(view, EngineView::Running { .. })
}

#[tokio::test]
async fn it_runs_and_frees_its_place_when_stopped() {
    let bench = Bench::new().await;
    for _ in 0..2 {
        let (host, mut views) = EngineHost::start(bench.config.clone(), vec![]).unwrap();
        until(&mut views, running).await;
        tokio::task::spawn_blocking(|| host.stop()).await.unwrap();
        let after = connect(&bench.config.endpoint).await;
        assert!(matches!(after, Err(ClientError::NotRunning(_))));
    }
}

#[tokio::test]
async fn it_uses_the_engine_already_running_and_takes_over_when_that_one_ends() {
    let bench = Bench::new().await;
    let test = async {
        let (stop, stopped) = oneshot::channel::<()>();
        let other = serve(bench.config.clone(), async { drop(stopped.await) });
        let other = spawn_local(other);
        drop(bench.watch().await); // engine kia đã chạy

        let (host, mut views) = EngineHost::start(bench.config.clone(), vec![]).unwrap();
        until(&mut views, running).await;
        assert!(!other.is_finished(), "không được đẩy engine đang chạy ra");

        stop.send(()).unwrap();
        other.await.unwrap().unwrap();
        until(&mut views, |v| *v == EngineView::Starting).await;
        until(&mut views, running).await;
        tokio::task::spawn_blocking(|| host.stop()).await.unwrap();
    };
    LocalSet::new().run_until(test).await;
}

#[tokio::test]
async fn a_port_taken_by_another_program_is_named_until_it_is_free() {
    let bench = Bench::new().await;
    let squatter = std::net::TcpListener::bind(("127.0.0.1", bench.config.port)).unwrap();
    let (host, mut views) = EngineHost::start(bench.config.clone(), vec![]).unwrap();
    let taken = |v: &EngineView| {
        *v == EngineView::Stopped {
            code: "PORT_IN_USE".into(),
        }
    };
    until(&mut views, taken).await;
    drop(squatter);
    until(&mut views, running).await;
    tokio::task::spawn_blocking(|| host.stop()).await.unwrap();
}
