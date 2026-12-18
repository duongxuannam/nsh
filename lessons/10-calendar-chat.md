# 10 · Calendar và Chat

Hoàn thành từng tính năng với dữ liệu giả trước khi nối API.

## 10.1 · Calendar Engine & Thẻ lời mời `.ics`
- **Tham khảo:** `mailstream/Engine/src/ics.rs`, `Engine/src/calendar.rs`, `Engine/src/calendar_api.rs`
- [ ] Viết parser file `.ics` (VEVENT, thời gian, múi giờ `iana-time-zone`, người tham dự, link Meet/Teams).
- [ ] Hiển thị **Invitation Card** ngay đầu Email Reader cho phép bấm `Accept / Tentative / Decline`.
- [ ] Đồng bộ lịch Google Calendar & Microsoft Graph Calendar vào SQLite.

## 10.2 · Giao diện Calendar (`ui-calendar`)
- **Tham khảo:** `mailstream/NSH/crates/calendar/`, `GPUI/src/calendar.rs`
- [ ] Xây từ nhỏ đến lớn: thẻ sự kiện (`EventCard`) $\rightarrow$ danh sách `Agenda` $\rightarrow$ lưới `Day / Week Timeline` (vạch giờ hiện tại, sự kiện cả ngày, cảnh báo trùng lịch) $\rightarrow$ form tạo/sửa/xóa sự kiện.

## 10.3 · Chat Engine & Giao diện Chat (`ui-chat`)
- **Tham khảo:** `mailstream/Engine/src/chat.rs`, `Engine/src/chat_api.rs`, `Engine/src/chat_markup.rs`, `NSH/crates/chat/`
- [ ] Tích hợp Google Chat API (danh sách Spaces/DMs, đồng bộ tin nhắn, gửi tin nhắn trả lời theo thread).
- [ ] Parse Markdown tin nhắn chat bằng `pulldown-cmark`.
- [ ] Dựng UI Chat (danh sách phòng chat trong Sidebar + khung hội thoại).

## Bài kiểm tra cuối chương

- [ ] Thử lời mời khác múi giờ, sự kiện cả ngày và trùng lịch. Đổi phòng liên tục khi tải, kiểm tra trả lời đúng thread và không nhân đôi tin.

**Tự giải thích** — Khóa nào phân biệt hai lần xuất hiện của một sự kiện lặp?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](11-advanced.md)
