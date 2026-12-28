/// Một cửa sổ của trình duyệt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppWindow {
    /// Đủ để tìm lại đúng cửa sổ này từ tiến trình khác. Cửa sổ đã đóng thì không khớp với cửa sổ nào nữa.
    pub id: String,
    /// Thứ cho biết nó đang mở trang nào: địa chỉ trên macOS, tên ứng dụng có địa chỉ trong đó trên Windows.
    pub page: String,
}

/// Đang ở lúc nào, tính từ khi cửa sổ chat mở xong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    /// Con trỏ rời chỗ cũ là do trình duyệt, chưa thể là người dùng tự chuyển.
    JustOpened,
    Later,
    /// Một cửa sổ chat khác đang mở. Trình duyệt giữ con trỏ mà chưa biết ở cửa sổ nào thì là vì cửa sổ kia, đừng trả về chỗ cũ của ta.
    AnotherIsOpening,
}
