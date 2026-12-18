# Nhật ký học MailStream

**Đang học** — [02 · Workspace, mô hình và dữ liệu giả](lessons/02-architecture.md).

**Việc tiếp theo** — Đọc `lessons/02-architecture.md` và dựng Cargo Workspace (`engine`, `ffi`, `cli`) trong `mailstream-scratch`.

[Quay lại lộ trình](PLAN.md)

## Nhật ký từng buổi

Cập nhật dòng đang học phía trên và ghi một dòng sau mỗi buổi. Đánh dấu từng việc ngay trong file chương.

| Ngày | Bài | Đã tự làm được gì? | Lệnh hoặc ca kiểm tra và kết quả | Vướng mắc và bước tiếp |
|---|---|---|---|---|
| 2026-12-18 | 00 · Môi trường Windows | Kiểm tra & cài đủ MSVC Build Tools, nâng Rust lên `1.100.1`, build và chạy thành công `mailstream-nsh` ở chế độ `--seed`, trải nghiệm UI 3 cột và phím tắt. | `cargo build -p mailstream-nsh --features seed` (OK); `.\target\debug\mailstream-nsh.exe --seed` (mở app 8m05s, thoát code 0); `cargo test -p mailstream-engine otp` trên `1.94.1` lỗi `E0432` (`cfg(unix)` trong `device_sync_tests.rs`). | Đã xong Chương 00. Bước tiếp: Chương 01 · Rust qua bài tập email. |
| 2026-12-18 | 01 · Rust qua bài tập email | Hoàn thành 01.1 (`model`, `source`), 01.2 (`sync_lab`, `trace_lab`, `retry_lab`) và bài kiểm tra cuối chương (`exam_01`). | `cargo test` trong `rust-lab`: `17 passed; 0 failed` (`0.21s`); `cargo clippy --all-targets` pass. | Đã xong Chương 01. Bước tiếp: Chương 02 · Workspace, mô hình và dữ liệu giả. |

## Kết quả đo từ chương 09

| Ngày, máy và build | Dữ liệu | Thao tác | Median | p95 | Ghi chú |
|---|---|---|---|---|---|
