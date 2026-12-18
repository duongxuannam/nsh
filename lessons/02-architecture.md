# 02 · Workspace, mô hình và dữ liệu giả

Dựng Engine nhỏ đủ để CLI liệt kê và mở thư mẫu.

## 02.1 · Khởi tạo Git & Cargo Workspace
- [ ] Chạy `git init` trong `mailstream-scratch/` và tạo `.gitignore` (bỏ qua `/target`, `*.db`, `.env`, token).
- [ ] Tạo `Cargo.toml` gốc với cấu trúc workspace chia nhỏ ngay từ đầu:
  ```text
  mailstream-scratch/
  ├── Cargo.toml
  └── crates/
      ├── engine/        # Lõi backend (sync, db, oauth, mime...)
      ├── ffi/           # HTML sanitizer, display models, cầu nối
      ├── cli/           # Binary dòng lệnh để test & tự động hóa
      └── ui/            # Giao diện Desktop (tách tiếp thành crate con ở chương 04)
  ```
- [ ] Đặt tên package CLI là `scratch-cli` và khai báo dependency theo path tới engine. Tạo `hello world` ở `crates/cli` gọi 1 hàm từ `crates/engine`.
- [ ] **Tiêu chí hoàn thành:** `cargo run -p scratch-cli` in ra kết quả và `cargo test` pass 100%.

## 02.2 · Mô hình dữ liệu lõi (`model.rs`)
- **Tham khảo:** `mailstream/Engine/src/model.rs`, `Engine/src/json.rs`
- [ ] Định nghĩa các struct nền tảng (có `Serialize`, `Deserialize`):
  - `Account` (id, email, provider: Gmail/Graph/IMAP, display_name)
  - `Address` (name, email)
  - `MessageEnvelope` (account_id, id, thread_id, from, to, cc, subject, snippet, date, is_unread, is_starred, labels)
  - `MessageBody` (text_plain, text_html, attachments)
  - `ThreadSummary` (thread_id, subject, participants, message_count, last_date, unread_count)
- [ ] **Tiêu chí hoàn thành:** Unit test serialize/deserialize JSON khớp mẫu.

## 02.3 · Mock Server & Dữ liệu giả (`shots.rs`, `fake_server.rs`)
- **Tham khảo:** `mailstream/Engine/src/shots.rs`, `Engine/src/fake_server.rs`, `Engine/src/fake_imap.rs`
- [ ] Định nghĩa trait `MailProvider` (các hàm: `list_messages`, `get_message`, `sync_delta`, `modify_labels`, `send_message`).
- [ ] Viết `SeedProvider` sinh ra bộ dữ liệu mẫu phong phú (hội thoại nhiều thư, email HTML đẹp, newsletter, lời mời họp `.ics`, email có OTP, file đính kèm).
- [ ] Bắt đầu với list và get. Dùng ID cố định, tạo 20 thư thuộc 2 tài khoản, có hai thư trùng ID ở hai tài khoản. Mở rộng trait khi có ca sử dụng tương ứng.
- [ ] Chạy hai lần với cùng seed và so sánh thứ tự, số thư chưa đọc, nội dung thư đầu tiên. Thêm chế độ trả kết quả chậm hoặc lỗi theo yêu cầu.

## 02.4 · Ranh giới module

- [ ] Nếu tạo rust-lab ở chương 01, thêm nó vào members. Dùng cargo tree để kiểm tra Engine độc lập với UI.
- [ ] Vẽ hai đường đi trong repo gốc. NSH dùng Engine và FFI, CLI gửi lệnh qua IPC đến dịch vụ Engine. Đọc NSH/Cargo.toml và Engine/src/control.rs.
- [ ] Tiêm SeedProvider qua constructor. Thay bằng provider báo lỗi mà không sửa logic hiển thị.
- [ ] Cho CLI gọi trực tiếp Engine ở bản đầu. Thử list, show và ID không tồn tại. Chuyển CLI sang pipe ở chương 08.
- [ ] Quy định Engine giữ dữ liệu thư, UI giữ lựa chọn và focus. Viết test đổi mailbox khi đang chọn một thư.

## Bài kiểm tra cuối chương

- [ ] CLI hiển thị đúng 20 thư, phân biệt hai tài khoản và báo lỗi có thể hiểu được khi thiếu ID.

**Tự giải thích** — Vì sao ThreadRow chỉ cần phát sự kiện chọn thư? Ai sở hữu trạng thái đã đọc?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](03-native-shell.md)
