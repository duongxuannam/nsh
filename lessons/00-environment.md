# 00 · Môi trường Windows

Chạy được MailStream mẫu và mô tả một luồng UI.

## 00.1 · Cài đặt các công cụ bắt buộc trên Windows
- [x] **Git:** Kiểm tra `git --version`. (`git version 2.53.0.windows.2`)
- [x] **Visual Studio Build Tools (MSVC C++):** Cài *Desktop development with C++* (gồm MSVC linker + Windows 10/11 SDK) để Rust biên dịch được các crate native Windows (`windows-sys`, `nsh-platform-windows`, SQLite/Turso). *(Đã kiểm chứng khi compile 300+ crate của `mailstream-engine`)*
- [x] **Rust Toolchain (`rustup`):** (`1.94.1`, `stable-x86_64-pc-windows-msvc`, `rustfmt 1.8.0-stable`, `clippy 0.1.94`)
  - Cài qua `winget install Rustlang.Rustup` hoặc `https://rustup.rs`.
  - Chọn bản mới nhất hỗ trợ `edition = "2024"` (`rustc --version`, `cargo --version`).
  - Cài thêm component hữu ích: `rustup component add rustfmt clippy`.
- [ ] **Công cụ CLI phụ trợ (tùy chọn nhưng nên có):**
  - `sqlite3` (hoặc DB Browser for SQLite) để soi trực tiếp file `mail.db`.
  - `cargo-nextest` hoặc `cargo-watch` để tự động chạy test khi lưu file.
  - [x] `node` / `npm` (`v22.22.2` / `10.9.7`) (chỉ cần ở chương 11 nếu muốn chạy/test `Push/` và `SyncDrop/` Cloudflare Workers).
- [x] **Tiêu chí hoàn thành:** Chạy `rustc --version`, `cargo --version`, `cargo clippy --version` không lỗi.

## 00.2 · Chạy repo mẫu trên Windows

- [x] Mở terminal trong thư mục `learning/mailstream`. Đọc `Cargo.toml` và `NSH/Cargo.toml`, xác định package, binary và feature.
- [x] Chạy `cargo test -p mailstream-engine otp`. Kiểm tra có test thực sự chạy. Nếu lỗi build, lưu lỗi đầu tiên cùng phiên bản Rust. *(Trên Windows với `rustc 1.94.1`, gặp lỗi `E0432` ở `device_sync_tests.rs` do `tagging_tests`/`tagsync_tests` bị giới hạn `#[cfg(all(test, unix))]`, và 2 lỗi cú pháp mới ở `mail_tests.rs`)*
- [x] Chạy `cargo run -p mailstream-nsh --features seed -- --seed`. Feature bật mã tạo dữ liệu mẫu khi biên dịch, cờ runtime chọn chế độ đó khi chạy. *(Đã nâng Rust lên `1.100.1` và chạy thành công `mailstream-nsh.exe --seed`)*
- [x] Chọn một hội thoại, đổi thư mục, thử phím tắt. Ghi lại thay đổi ở cả ba cột và một hành vi bạn muốn tự dựng.
- [ ] Đặt breakpoint tại `NSH/src/main.rs` hoặc thêm log trong bài thực hành riêng. Giải thích đường đi từ tham số dòng lệnh đến màn hình đầu tiên. *(Đã đọc `NSH/src/main.rs` và hiểu luồng `--seed`)*

## Bài kiểm tra cuối chương

- [x] Ghi phiên bản công cụ và kết quả test. Mở được hộp thư mẫu mà không cần đăng nhập.

**Tự giải thích** — Vì sao chế độ seed cần cả feature và tham số khi chạy?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](01-rust.md)
