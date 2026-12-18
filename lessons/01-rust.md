# 01 · Rust qua bài tập email

Tạo các bài nhỏ bằng cargo new --lib rust-lab trong learning/mailstream-scratch. Có thể làm bài kiểm tra cuối chương trước nếu đã vững Rust.

## 01.1 · Dữ liệu và quyền sở hữu

- [x] Dùng struct và enum biểu diễn Message, Mailbox, MailAction. Match đủ các biến thể.
- [x] Viết hàm mượn &Message để đọc subject, rồi sửa trạng thái bằng &mut Message.
- [x] Dùng Option cho subject trống và Result cho dữ liệu lỗi. Thử JSON thiếu trường.
- [x] Trả về đoạn xem trước kiểu &str mượn từ body. Thử chuỗi tiếng Việt có emoji.
- [x] Lọc, sắp xếp 1.000 thư bằng iterator và nhóm bằng HashMap. Kiểm tra khi ngày gửi bằng nhau.
- [x] Viết trait đọc thư và hai implementation trả dữ liệu hoặc lỗi. Dùng chung một bộ test.

## 01.2 · Đồng thời và debug

- [x] Chia module, giới hạn pub và chạy cargo test cho từng module.
- [x] Dùng Tokio giả lập tải 100 thư, giới hạn số tác vụ đồng thời và đo số tác vụ cao nhất.
- [x] Dùng Arc và Mutex bảo vệ bộ đếm. So sánh RwLock khi có nhiều lượt đọc.
- [x] Gửi kết quả qua channel và kiểm tra worker kết thúc khi UI đóng.
- [x] Dùng tracing theo request_id để tìm một phản hồi chậm. Tránh log token và nội dung thư.
- [x] Viết mock mô phỏng lỗi mạng ở trang thứ hai rồi thử lại. Kiểm tra không thêm thư trùng.

## Bài kiểm tra cuối chương

- [x] Từ file trống, viết hàm tải, lọc thư chưa đọc và báo lỗi từng tài khoản. Chạy test với dữ liệu rỗng, trùng và sai định dạng.

**Tự giải thích** — Khi nào cần sở hữu String? Vì sao giữ khóa qua await dễ làm tác vụ khác phải chờ?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](02-architecture.md)
