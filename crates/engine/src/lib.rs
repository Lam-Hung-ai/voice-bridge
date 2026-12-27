//! Chạy một lượt nói từ đầu tới cuối: thu micro, đưa tiếng vào trang chat qua extension, nhận chữ về, thử lại khi hỏng.
//!
//! Mã ở đây dùng chung cho mọi hệ điều hành. Thứ duy nhất khác nhau giữa các hệ nằm sau [`desktop::Desktop`].

/// Ghi một dòng ra màn hình server. Không bao giờ đưa nội dung nói vào đây.
macro_rules! log {
    ($($t:tt)*) => { eprintln!($($t)*) };
}

pub mod chat_pages;
pub mod client;
pub mod config;
pub mod desktop;
pub mod dictation;
mod engine;
mod mic;
mod server;
pub mod settings;
pub mod state;
mod turn;

pub use server::serve;
pub use turn::Fail;

/// Một đối tượng JSON: thứ đi qua lại giữa engine, extension và dòng lệnh.
pub type Object = serde_json::Map<String, serde_json::Value>;
