//! Thu micro thật, ra từng khung 20 ms. Mỗi hệ điều hành một cách, cùng một giao diện: `open`, `next`, `close`, và `list`.

use serde::{Deserialize, Serialize};

/// Một micro, để người dùng chọn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Microphone {
    /// Tên hệ điều hành dùng để nhận ra đúng thiết bị đó ở lần chạy sau.
    pub id: String,
    /// Tên cho người đọc. Lưu cả trong cài đặt, để micro đang rút ra vẫn gọi được tên.
    pub name: String,
}

/// Micro thu cho lượt này: đúng cái người dùng chọn nếu đang cắm, không thì cái mặc định của hệ thống. Thà nghe bằng micro khác còn hơn
/// không nghe được gì; cửa sổ cài đặt có báo là micro đã chọn không còn cắm.
#[cfg_attr(test, allow(dead_code, reason = "bài thử dùng micro giả"))]
fn choose<'a>(
    plugged: &'a [Microphone],
    chosen: Option<&str>,
    default: &str,
) -> Option<&'a Microphone> {
    let find = |id: &str| plugged.iter().find(|m| m.id == id);
    let wanted = chosen.and_then(find);
    if chosen.is_some() && wanted.is_none() {
        log::warn!("micro đã chọn không cắm, dùng micro mặc định");
    }
    wanted.or_else(|| find(default)).or(plugged.first())
}

#[cfg(target_os = "linux")]
#[cfg_attr(test, allow(dead_code, reason = "bài thử dùng micro giả"))]
mod pipewire;
#[cfg(all(target_os = "linux", not(test)))]
pub use pipewire::{Mic, list};

#[cfg(not(target_os = "linux"))]
#[cfg_attr(test, allow(dead_code, reason = "bài thử dùng micro giả"))]
mod recorder;
#[cfg(not(any(target_os = "linux", test)))]
pub use recorder::{Mic, list};

/// Bài thử đơn vị không bao giờ mở micro thật của máy.
#[cfg(test)]
pub mod fake;
#[cfg(test)]
pub use fake::Mic;
