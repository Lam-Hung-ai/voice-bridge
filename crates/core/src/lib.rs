//! Phần thuần của Voice bridge: nghe ra lúc nào có tiếng, phát nhanh chậm ra sao, chọn trang nào, chữ có đáng ngờ không,
//! phím nói đang được giữ hay chạm, bao giờ trả lại clipboard.
//! Không mạng, không tệp, không hệ điều hành, không đồng hồ: thời gian do bên gọi đưa vào.

pub mod audio;
pub mod error_code;
pub mod pacer;
pub mod paste;
pub mod shortcut;
pub mod sources;
pub mod talk_key;
pub mod text;
pub mod words;
