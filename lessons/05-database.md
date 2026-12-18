# 05 · Lưu trữ, MIME và hội thoại

Đưa thư mẫu qua parser vào DB tạm và mở lại được sau khi thoát.

## 05.1 · Bộ phân tích MIME, Text & Trích xuất OTP (`mime_parse.rs`, `text.rs`, `otp.rs`)
- **Tham khảo:** `mailstream/Engine/src/mime_parse.rs`, `Engine/src/mime.rs`, `Engine/src/text.rs`, `Engine/src/otp.rs`
- [ ] Viết parser giải mã header RFC 2047 (`=?UTF-8?B?...?=`), charset (`encoding_rs`), `quoted-printable`, `base64`.
- [ ] Tách cấu trúc `multipart/alternative`, `multipart/mixed`, `multipart/related` (ảnh inline `Content-ID` / `cid:`).
- [ ] Viết hàm tạo `snippet` (đoạn xem trước ngắn gọn, loại bỏ chữ ký/quote thừa).
- [ ] Viết `otp.rs`: dùng regex + ngữ cảnh nhận diện mã xác thực 4–8 chữ số từ email.
- [ ] **Tiêu chí hoàn thành:** Bộ unit test với các file `.eml` mẫu (tiếng Việt UTF-8, đính kèm ảnh, email chứa mã OTP) đều parse chính xác.

## 05.2 · Bộ gom luồng hội thoại (`threader.rs`)
- **Tham khảo:** `mailstream/Engine/src/threader.rs`
- [ ] Implement thuật toán gom thư thành Thread dựa trên `thread_id` (từ Gmail) hoặc các header chuẩn RFC (`Message-ID`, `In-Reply-To`, `References`, fallback theo `Normalized Subject`).
- [ ] Tính toán lại metadata của Thread (số thư chưa đọc, danh sách người tham gia, thời gian thư mới nhất).
- [ ] **Tiêu chí hoàn thành:** Unit test với chuỗi 5 thư Reply/Reply-All bị đảo lộn thứ tự vẫn gom đúng thành 1 thread theo đúng trình tự thời gian.

## 05.3 · Tầng lưu trữ cục bộ SQLite / Turso (`cache.rs`)
- **Tham khảo:** `mailstream/Engine/src/cache.rs`
- [ ] Tạo file database cục bộ `mail.db`, bật chế độ `WAL` (Write-Ahead Logging) để giảm tranh chấp đọc/ghi. Mô phỏng trường hợp writer bận.
- [ ] Viết hệ thống schema migration đơn giản (bảng `schema_version`).
- [ ] Tạo lần lượt các bảng: `accounts`, `threads`, `messages`, `message_bodies`, `attachments`, `sync_state`.
- [ ] Kiểm tra driver bằng một bảng thử. Nếu thiếu FTS5, dùng SQLite có FTS5 hoặc tìm tuyến tính cho MVP rồi ghi lại lựa chọn. Tạo bảng ảo `FTS5` (`messages_fts`) để tìm kiếm full-text theo `subject`, `from`, `body_text`.
- [ ] Viết các hàm CRUD cơ bản: `upsert_account`, `upsert_message`, `list_threads(limit, offset)`, `search_messages(query)`.
- [ ] **Tiêu chí hoàn thành:** Unit test chèn 100 email giả vào DB tạm (`tempfile`), truy vấn `list_threads` và tìm kiếm FTS5 trả đúng kết quả sau khi thêm, sửa, xóa và mở lại DB. Đo mốc 5 ms riêng ở chương 09.

## 05.4 · Tính nhất quán

- [ ] Dùng khóa gồm tài khoản và ID từ provider. Xóa một tài khoản và kiểm tra dữ liệu còn lại.
- [ ] Chạy migration trên DB mới, DB phiên bản cũ và DB đã cập nhật. So sánh số thư.
- [ ] Ngắt transaction giữa lúc lưu message và cập nhật thread. Mở lại để kiểm tra rollback.
- [ ] Nạp cùng một trang hai lần. Đối chiếu số thư, unread và kết quả tìm kiếm.
- [ ] Thử hai hội thoại trùng tiêu đề nhưng khác người gửi và thiếu References. Ghi rõ quy tắc tránh gộp nhầm.

## Bài kiểm tra cuối chương

- [ ] Nhập bộ .eml hai lần, khởi động lại và tìm lại một thư tiếng Việt. Đối chiếu số thread và unread với bộ mẫu.

**Tự giải thích** — Khi xóa một thư, những bảng và chỉ mục nào cần cập nhật cùng nhau?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](06-offline.md)
