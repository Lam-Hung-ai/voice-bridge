//! Chạy một lượt nói từ đầu tới cuối: thu micro, đưa tiếng vào trang chat qua extension, nhận chữ về, thử lại khi hỏng.
//!
//! Mã ở đây dùng chung cho mọi hệ điều hành. Thứ duy nhất khác nhau giữa các hệ nằm sau [`desktop::Desktop`].
//!
//! Nhật ký đi qua `log`; chương trình gọi quyết định ghi ở đâu. Không bao giờ đưa nội dung nói vào nhật ký, trừ mức `trace`.

pub mod browsers;
pub mod chat_pages;
pub mod client;
pub mod config;
pub mod desktop;
pub mod dictation;
mod engine;
pub mod history;
pub mod host;
pub mod mic;
mod notifier;
mod server;
pub mod settings;
pub mod state;
mod turn;

pub use server::{ServeError, Server, serve};
pub use turn::Fail;

/// Một đối tượng JSON: thứ đi qua lại giữa engine, extension và dòng lệnh.
pub type Object = serde_json::Map<String, serde_json::Value>;
