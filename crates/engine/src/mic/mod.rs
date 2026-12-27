//! Thu micro thật, ra từng khung 20 ms. Mỗi hệ điều hành một cách, cùng một giao diện: `open`, `next`, `close`.

#[cfg(target_os = "linux")]
#[cfg_attr(test, allow(dead_code, reason = "bài thử dùng micro giả"))]
mod pipewire;
#[cfg(all(target_os = "linux", not(test)))]
pub use pipewire::Mic;

#[cfg(not(target_os = "linux"))]
#[cfg_attr(test, allow(dead_code, reason = "bài thử dùng micro giả"))]
mod recorder;
#[cfg(not(any(target_os = "linux", test)))]
pub use recorder::Mic;

/// Bài thử đơn vị không bao giờ mở micro thật của máy.
#[cfg(test)]
pub mod fake;
#[cfg(test)]
pub use fake::Mic;
