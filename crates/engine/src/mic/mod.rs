//! Thu micro thật, ra từng khung 20 ms. Mỗi hệ điều hành một cách, cùng một giao diện: `open`, `next`, `close`.

#[cfg(target_os = "linux")]
mod pipewire;
#[cfg(target_os = "linux")]
pub use pipewire::Mic;

#[cfg(not(target_os = "linux"))]
mod recorder;
#[cfg(not(target_os = "linux"))]
pub use recorder::Mic;
