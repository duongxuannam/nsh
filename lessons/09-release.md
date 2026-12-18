# 09 · Đa tài khoản, kiểm thử và phát hành Windows

Hoàn thiện bản Windows dùng hằng ngày.

## 09.1 · Kết nối Provider thật — Microsoft Graph API (`graph/`)
- **Tham khảo:** `mailstream/Engine/src/graph/`
- [ ] Implement `GraphProvider` cho Outlook/Microsoft 365:
  - Dùng `delta` link cho Incremental Sync.
  - Đồng bộ folder (`Inbox`, `SentItems`, `Archive`, `DeletedItems`) và categories.
- [ ] **Tiêu chí hoàn thành:** Đăng nhập và sync song song 2 tài khoản (1 Gmail + 1 Outlook) trong cùng `mail.db`.

## 09.2 · Outlook

- [ ] Nối nút Microsoft vào OAuth. Lưu delta link riêng cho từng thư mục và tài khoản.
- [ ] Chuyển thư giữa hai thư mục, thử delta hết hạn và kiểm tra không trùng thư.
- [ ] Dùng lại test đọc, archive, gửi và Undo trên Graph. Đăng xuất Outlook trong lúc Gmail đang đồng bộ.

## 09.3 · Tải & Cache Avatar người gửi (`avatars/`)
- **Tham khảo:** `mailstream/Engine/src/avatars/`
- [ ] Tạo chữ cái viết tắt + màu nền nhất quán theo địa chỉ email (fallback).
- [ ] Tải & resize ảnh đại diện (Gravatar / BIMI SVG via `resvg` + DNS TXT via `hickory-resolver`), lưu cache cục bộ.

## 09.4 · Tối ưu Pre-warming Reader & Tìm kiếm đa tầng
- [ ] Khi người dùng di chuột hoặc dùng `j/k` dừng ở 1 dòng thread, gọi Engine tải/parse trước HTML ở nền (Pre-warm) để lúc mở thư hiển thị gần như tức thì.
- [ ] Nối thanh tìm kiếm: hiện ngay kết quả từ SQLite FTS5 cục bộ, đồng thời gọi tìm kiếm trên server (Gmail IMAP/API) rồi gộp kết quả vào.

## 09.5 · Thông báo hệ điều hành Windows & OTP
- **Tham khảo:** `mailstream/Engine/src/notifications.rs`
- [ ] Khi `daemon` nhận thư mới: bắn Windows Toast Notification.
- [ ] Nếu `otp.rs` phát hiện mã xác thực: hiện thông báo ưu tiên kèm nút **Copy Code** 1 chạm.

## 09.6 · Debug và đo hiệu năng

- [ ] Chạy cargo fmt --all -- --check, cargo clippy --workspace --all-targets và cargo test --workspace. Ghi lại lỗi đầu tiên, tạo test tái hiện rồi sửa.
- [ ] Dùng build release, ghi cấu hình máy, DPI, tần số màn hình và kích thước dữ liệu. Tách lần mở lạnh và mở lại.
- [ ] Đo 30 lần truy vấn 100 thư và thời gian tới khung hình có dữ liệu. Ghi median và p95, đối chiếu mục tiêu 5 ms và 100 ms.
- [ ] Cuộn 10.000 rồi 100.000 dòng. Đo RAM, CPU, số dòng được render và p95 thời gian khung hình. Ngân sách 60 Hz là 16,7 ms, 120 Hz là 8,3 ms.
- [ ] Mở liên tiếp 10 thư trong đó có HTML 20 MB. Kiểm tra thư cuối, độ trễ nhập phím và RAM sau khi đóng Reader.

## 09.7 · Đóng gói Windows

- [ ] Đọc `.github/workflows/windows.yml` và `.github/workflows/build.yml`. Đối chiếu feature và tài nguyên runtime.
- [ ] Chạy `cargo build --release` trong workspace tự viết. Nhúng icon, đóng gói ZIP hoặc installer.
- [ ] Giải nén sang thư mục mới, chạy bằng tài khoản Windows thông thường, thử offline rồi nâng cấp trên DB mẫu.

## Bài kiểm tra cuối chương

- [ ] Chạy bản đóng gói ở thư mục mới. Thử hai tài khoản, offline, reconnect, tìm, gửi và mở lại. Ghi kết quả cùng lỗi còn tồn tại.

**Tự giải thích** — Nếu cuộn chậm, bạn phân biệt chi phí truy vấn, layout và render bằng phép đo nào?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](10-calendar-chat.md)
