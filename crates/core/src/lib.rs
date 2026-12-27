//! Phần thuần của Voice bridge: nghe ra lúc nào có tiếng, phát nhanh chậm ra sao, chọn trang nào, chữ có đáng ngờ không.
//! Không mạng, không tệp, không hệ điều hành, không đồng hồ: thời gian do bên gọi đưa vào.

pub mod audio;
pub mod error_code;
pub mod pacer;
pub mod sources;
pub mod text;
