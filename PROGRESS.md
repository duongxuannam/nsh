# Nhật ký học MailStream

**Đang học** — [04 · Giao diện hộp thư với --seed](lessons/04-mail-ui.md).

**Việc tiếp theo** — Đọc `lessons/04-mail-ui.md` và bắt đầu dựng các widget nguyên tử + danh sách thư và bố cục 3 cột hộp thư (`v0.2–0.3`).

[Quay lại lộ trình](PLAN.md)

## Nhật ký từng buổi

Cập nhật dòng đang học phía trên và ghi một dòng sau mỗi buổi. Đánh dấu từng việc ngay trong file chương.

| Ngày | Bài | Đã tự làm được gì? | Lệnh hoặc ca kiểm tra và kết quả | Vướng mắc và bước tiếp |
|---|---|---|---|---|
| 2026-12-18 | 00 · Môi trường Windows | Kiểm tra & cài đủ MSVC Build Tools, nâng Rust lên `1.100.1`, build và chạy thành công `mailstream-nsh` ở chế độ `--seed`, trải nghiệm UI 3 cột và phím tắt. | `cargo build -p mailstream-nsh --features seed` (OK); `.\target\debug\mailstream-nsh.exe --seed` (mở app 8m05s, thoát code 0); `cargo test -p mailstream-engine otp` trên `1.94.1` lỗi `E0432` (`cfg(unix)` trong `device_sync_tests.rs`). | Đã xong Chương 00. Bước tiếp: Chương 01 · Rust qua bài tập email. |
| 2026-12-18 | 01 · Rust qua bài tập email | Hoàn thành 01.1 (`model`, `source`), 01.2 (`sync_lab`, `trace_lab`, `retry_lab`) và bài kiểm tra cuối chương (`exam_01`). | `cargo test` trong `rust-lab`: `17 passed; 0 failed` (`0.21s`); `cargo clippy --all-targets` pass. | Đã xong Chương 01. Bước tiếp: Chương 02 · Workspace, mô hình và dữ liệu giả. |
| 2026-12-22 | 02 · Workspace, mô hình và dữ liệu giả | Dựng Cargo Workspace (`engine`, `ffi`, `cli`, `ui`, `rust-lab`), viết `model.rs`, `MailProvider`, `SeedProvider` (20 thư/2 tài khoản, có ID trùng), `UiSelectionState` và `scratch-cli` (`list`, `show`). | `cargo test` (23 passed); `scratch-cli list` (12 + 8 = 20 thư); `show acc-personal msg-shared-01` vs `acc-work msg-shared-01` phân biệt đúng; ID thiếu trả exit code 1. | Đã xong Chương 02. Bước tiếp: Chương 03 · Native Shell trên Windows. |
| 2026-12-24 | 03 · Native Shell trên Windows (`v0.1`) | Hoàn thành Design Tokens (`AdaptiveColor` Light/Dark) và 6 demo Native Shell (`theme_window`, `counter`, `calculator`, `todo`, `file_explorer`, `mini_chat`) kèm kiểm thử tự động `nsh-testing`. | `cargo test -p scratch-ui --test mini_chat_test -- --nocapture` pass (chặn đúng dữ liệu cũ `#general`, render +100 tin mất `13.57ms`, đóng app giải phóng worker về `0`); toàn workspace `24 passed; 0 failed`. | Đã xong Chương 03 (`v0.1`). Bước tiếp: Chương 04 · Giao diện hộp thư với `--seed`. |

## Kết quả đo từ chương 09

| Ngày, máy và build | Dữ liệu | Thao tác | Median | p95 | Ghi chú |
|---|---|---|---|---|---|
