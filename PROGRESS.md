# Nhật ký học MailStream

**Đang học** — [03 · Native Shell trên Windows](lessons/03-native-shell.md).

**Việc tiếp theo** — Đọc `lessons/03-native-shell.md` và mở cửa sổ Native Shell đầu tiên trên Windows (`v0.1`).

[Quay lại lộ trình](PLAN.md)

## Nhật ký từng buổi

Cập nhật dòng đang học phía trên và ghi một dòng sau mỗi buổi. Đánh dấu từng việc ngay trong file chương.

| Ngày | Bài | Đã tự làm được gì? | Lệnh hoặc ca kiểm tra và kết quả | Vướng mắc và bước tiếp |
|---|---|---|---|---|
| 2026-12-18 | 00 · Môi trường Windows | Kiểm tra & cài đủ MSVC Build Tools, nâng Rust lên `1.100.1`, build và chạy thành công `mailstream-nsh` ở chế độ `--seed`, trải nghiệm UI 3 cột và phím tắt. | `cargo build -p mailstream-nsh --features seed` (OK); `.\target\debug\mailstream-nsh.exe --seed` (mở app 8m05s, thoát code 0); `cargo test -p mailstream-engine otp` trên `1.94.1` lỗi `E0432` (`cfg(unix)` trong `device_sync_tests.rs`). | Đã xong Chương 00. Bước tiếp: Chương 01 · Rust qua bài tập email. |
| 2026-12-18 | 01 · Rust qua bài tập email | Hoàn thành 01.1 (`model`, `source`), 01.2 (`sync_lab`, `trace_lab`, `retry_lab`) và bài kiểm tra cuối chương (`exam_01`). | `cargo test` trong `rust-lab`: `17 passed; 0 failed` (`0.21s`); `cargo clippy --all-targets` pass. | Đã xong Chương 01. Bước tiếp: Chương 02 · Workspace, mô hình và dữ liệu giả. |
| 2026-12-22 | 02 · Workspace, mô hình và dữ liệu giả | Dựng Cargo Workspace (`engine`, `ffi`, `cli`, `ui`, `rust-lab`), viết `model.rs`, `MailProvider`, `SeedProvider` (20 thư/2 tài khoản, có ID trùng), `UiSelectionState` và `scratch-cli` (`list`, `show`). | `cargo test` (23 passed); `scratch-cli list` (12 + 8 = 20 thư); `show acc-personal msg-shared-01` vs `acc-work msg-shared-01` phân biệt đúng; ID thiếu trả exit code 1. | Đã xong Chương 02. Bước tiếp: Chương 03 · Native Shell trên Windows. |

## Kết quả đo từ chương 09

| Ngày, máy và build | Dữ liệu | Thao tác | Median | p95 | Ghi chú |
|---|---|---|---|---|---|
