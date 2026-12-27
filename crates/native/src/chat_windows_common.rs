/// Một cửa sổ của trình duyệt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppWindow {
    /// Đủ để tìm lại đúng cửa sổ này từ tiến trình khác. Cửa sổ đã đóng thì không khớp với cửa sổ nào nữa.
    pub id: String,
    /// Thứ cho biết nó đang mở trang nào: địa chỉ trên macOS, tên ứng dụng có địa chỉ trong đó trên Windows.
    pub page: String,
}
