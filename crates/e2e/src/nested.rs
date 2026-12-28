//! Một Hyprland riêng, nằm trong workspace ẩn của Hyprland thật: thử chèn chữ mà không đụng cửa sổ, clipboard hay phím của người dùng.

use crate::env::{Env, NESTED_PID};
use crate::{Res, pause};
use serde_json::Value;
use std::fmt::Write as _;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Đúng phần cấu hình dán của Omarchy, không nạp phần tự khởi động.
const CONFIG: &str = r#"
dofile("/usr/share/omarchy/default/hypr/bootstrap.lua")
require("default.hypr.helpers")
require("default.hypr.bindings.clipboard")
require("default.hypr.apps.terminals")
hl.config({
  misc = { disable_hyprland_logo = true },
  animations = { enabled = false },
  -- Phím giả của `wtype` có bảng mã riêng, chỉ khớp được theo ký hiệu.
  input = { resolve_binds_by_sym = true },
})
"#;
/// Thêm vào cấu hình đang chạy, ví dụ một phím người dùng tự gán.
pub fn configure(e: &Env, more: &str) -> Res {
    std::fs::write(e.path("hyprland.lua"), format!("{CONFIG}{more}\n"))?;
    e.cli.tool("hyprctl", &["reload"])?;
    pause(400);
    Ok(())
}

pub fn until<T>(what: &str, mut find: impl FnMut() -> Option<T>) -> Res<T> {
    let end = Instant::now() + Duration::from_secs(15);
    loop {
        if let Some(found) = find() {
            return Ok(found);
        }
        if Instant::now() > end {
            return Err(format!("chờ {what} quá 15 giây").into());
        }
        pause(100);
    }
}

fn script(path: &str, body: &str) -> Res {
    std::fs::write(path, format!("#!/bin/sh\n{body}\n"))?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
    Ok(())
}

fn names_in(dir: &str) -> Vec<String> {
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
    files
        .filter_map(|f| f.file_name().into_string().ok())
        .collect()
}

/// Mở Hyprland riêng và chuyển mọi lệnh sau đó của `e` sang nó.
pub fn open(e: &mut Env) -> Res {
    let (Ok(host), Ok(runtime)) = (
        std::env::var("WAYLAND_DISPLAY"),
        std::env::var("XDG_RUNTIME_DIR"),
    ) else {
        return Err("nhóm này cần chạy từ trong Hyprland".into());
    };
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none() {
        return Err("nhóm này cần chạy từ trong Hyprland".into());
    }
    std::fs::create_dir(e.path("bin"))?;
    // Thông báo ghi ra tệp thay vì hiện lên màn hình của người dùng.
    let log = e.path("notify.log");
    script(
        &e.path("bin/notify-send"),
        &format!("echo \"notify $*\" >> {log}; echo 7"),
    )?;
    script(&e.path("bin/gdbus"), &format!("echo \"close $*\" >> {log}"))?;
    let path = format!("{}:{}", e.path("bin"), std::env::var("PATH")?);
    e.set("PATH", &path);

    std::fs::write(e.path("hyprland.lua"), CONFIG)?;
    let mut start = String::from("unset HYPRLAND_INSTANCE_SIGNATURE HYPRLAND_CMD DISPLAY\n");
    let screen = Path::new(&runtime).join(host); // đường dẫn tuyệt đối thì giữ nguyên
    writeln!(start, "export WAYLAND_DISPLAY='{}'", screen.display())?;
    writeln!(start, "export XDG_RUNTIME_DIR='{}'", e.path("rt"))?;
    // Không để nó đụng systemd và D-Bus của phiên thật.
    start += "export DBUS_SESSION_BUS_ADDRESS=disabled: HYPRLAND_NO_SD_NOTIFY=1 HYPRLAND_NO_SD_VARS=1 HYPRLAND_NO_SD_TARGET=1 HYPRLAND_NO_CRASHREPORTER=1\n";
    writeln!(start, "echo $$ > '{}'", e.path(NESTED_PID))?;
    write!(
        start,
        "exec Hyprland -c '{}' > '{}' 2>&1",
        e.path("hyprland.lua"),
        e.path("hypr.log")
    )?;
    script(&e.path("start.sh"), &start)?;
    let lua = format!(
        r#"hl.exec_cmd("{}", {{ workspace = "special:voice-bridge-thu silent", no_initial_focus = true }})"#,
        e.path("start.sh")
    );
    let opened = Command::new("hyprctl")
        .args(["eval", &lua])
        .stdin(Stdio::null())
        .output()?;
    let answer = String::from_utf8_lossy(&opened.stdout).trim().to_owned();
    if answer != "ok" {
        return Err(format!("Hyprland không mở được phiên riêng: {answer}").into());
    }

    let sockets = e.path("rt/hypr");
    let signature = until("Hyprland riêng", || {
        names_in(&sockets)
            .into_iter()
            .find(|d| Path::new(&sockets).join(d).join(".socket.sock").exists())
    })?;
    let screen = until("màn hình của Hyprland riêng", || {
        names_in(&e.path("rt"))
            .into_iter()
            .find(|n| n.starts_with("wayland-") && !n.ends_with(".lock"))
    })?;
    e.set("HYPRLAND_INSTANCE_SIGNATURE", &signature);
    e.set("WAYLAND_DISPLAY", &screen);
    let errors = e.cli.tool("hyprctl", &["configerrors"])?;
    if !errors.is_empty() {
        return Err(format!("cấu hình Hyprland riêng có lỗi: {errors}").into());
    }
    // Cửa sổ ẩn không được vẽ, nên bên trong dùng một màn hình ảo.
    e.cli
        .tool("hyprctl", &["output", "create", "headless", "AO"])?;
    e.cli.tool(
        "hyprctl",
        &["dispatch", r#"hl.dsp.focus({ monitor = "AO" })"#],
    )?;
    Ok(())
}

/// Địa chỉ cửa sổ đầu tiên có lớp chứa `class`.
pub fn window(e: &Env, class: &str) -> Res<String> {
    until(&format!("cửa sổ {class}"), || {
        let clients = e.cli.tool("hyprctl", &["clients", "-j"]).ok()?;
        let clients: Value = serde_json::from_str(&clients).ok()?;
        clients.as_array()?.iter().find_map(|c| {
            let ours = c["class"].as_str()?.to_lowercase().contains(class);
            ours.then(|| c["address"].as_str().map(str::to_owned))?
        })
    })
}

pub fn active(e: &Env) -> Option<String> {
    let window = e.cli.tool("hyprctl", &["activewindow", "-j"]).ok()?;
    let window: Value = serde_json::from_str(&window).ok()?;
    window["address"].as_str().map(str::to_owned)
}

pub fn focus(e: &Env, window: &str) -> Res {
    let lua = format!(r#"hl.dsp.focus({{ window = "address:{window}" }})"#);
    e.cli.tool("hyprctl", &["dispatch", &lua])?;
    until("đổi cửa sổ", || {
        (active(e).as_deref() == Some(window)).then_some(())
    })?;
    pause(300);
    Ok(())
}
