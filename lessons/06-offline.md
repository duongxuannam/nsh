# 06 · Tích hợp Engine và UI offline

Chạy ứng dụng bằng DB riêng cho bài tập. Tách dữ liệu seed khỏi hồ sơ tài khoản thật.

## 06.1 · Thiết kế cầu nối State & Luồng sự kiện (Unidirectional Flow)
- **Tham khảo:** `mailstream/NSH/crates/core/src/engine.rs`, `NSH/crates/core/src/store.rs`
- [ ] Chạy `Engine` trên luồng nền Tokio; UI gửi `Command` qua channel và nhận `UiEvent` / `StateSnapshot` để cập nhật giao diện mà không bao giờ block main UI thread.
- [ ] Khi mở app: đọc ngay `mail.db` để vẽ màn hình đầu tiên (đo mục tiêu 100 ms ở chương 09), sau đó mới chạy sync mạng ở nền.

## 06.2 · Luồng sự kiện và khôi phục

- [ ] Gửi OpenThread kèm account_id, thread_id và request_id. Hiện loading khi chưa có body.
- [ ] Giả lập A về sau B. Kiểm tra B vẫn hiện và A chỉ cập nhật cache đúng khóa.
- [ ] Hủy tác vụ không còn cần thiết khi đổi tài khoản. Thử đóng UI giữa lúc worker trả kết quả.
- [ ] Nối tìm kiếm local, unread và archive vào DB. Khôi phục UI khi ghi lỗi.
- [ ] Lưu bản nháp, thoát rồi mở lại. Kiểm tra Unicode, người nhận và vị trí file đính kèm.
- [ ] Thử mở DB trống, DB đang bận và hồ sơ đã có thư. Phân biệt màn hình trống với lỗi đọc.

## Bài kiểm tra cuối chương

- [ ] Ngắt mạng, mở app, đọc, tìm, archive và lưu nháp. Mở lại khi vẫn offline và xác nhận từng thay đổi.

**Tự giải thích** — Hủy tác vụ và bỏ qua phản hồi cũ giải quyết hai vấn đề nào?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](07-gmail.md)
