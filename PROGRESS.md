# Nhật ký học MailStream

**Đang học** — [04 · Giao diện hộp thư với --seed](lessons/04-mail-ui.md) (đang ở **04.6 · Bộ làm sạch HTML Email & Chặn Tracking**).

**Việc tiếp theo** — Triển khai `crates/ffi/src/mail_html.rs` (04.6–04.7) rồi dựng `Email Reader` (04.8).

[Quay lại lộ trình](PLAN.md)

## Nhật ký từng buổi

Cập nhật dòng đang học phía trên và ghi một dòng sau mỗi buổi. Đánh dấu từng việc ngay trong file chương.

| Ngày | Bài | Đã tự làm được gì? | Lệnh hoặc ca kiểm tra và kết quả | Vướng mắc và bước tiếp |
|---|---|---|---|---|
| 2026-12-18 | 00 · Môi trường Windows | Kiểm tra & cài đủ MSVC Build Tools, nâng Rust lên `1.100.1`, build và chạy thành công `mailstream-nsh` ở chế độ `--seed`, trải nghiệm UI 3 cột và phím tắt. | `cargo build -p mailstream-nsh --features seed` (OK); `.\target\debug\mailstream-nsh.exe --seed` (mở app 8m05s, thoát code 0); `cargo test -p mailstream-engine otp` trên `1.94.1` lỗi `E0432` (`cfg(unix)` trong `device_sync_tests.rs`). | Đã xong Chương 00. Bước tiếp: Chương 01 · Rust qua bài tập email. |
| 2026-12-18 | 01 · Rust qua bài tập email | Hoàn thành 01.1 (`model`, `source`), 01.2 (`sync_lab`, `trace_lab`, `retry_lab`) và bài kiểm tra cuối chương (`exam_01`). | `cargo test` trong `rust-lab`: `17 passed; 0 failed` (`0.21s`); `cargo clippy --all-targets` pass. | Đã xong Chương 01. Bước tiếp: Chương 02 · Workspace, mô hình và dữ liệu giả. |
| 2026-12-22 | 02 · Workspace, mô hình và dữ liệu giả | Dựng Cargo Workspace (`engine`, `ffi`, `cli`, `ui`, `rust-lab`), viết `model.rs`, `MailProvider`, `SeedProvider` (20 thư/2 tài khoản, có ID trùng), `UiSelectionState` và `scratch-cli` (`list`, `show`). | `cargo test` (23 passed); `scratch-cli list` (12 + 8 = 20 thư); `show acc-personal msg-shared-01` vs `acc-work msg-shared-01` phân biệt đúng; ID thiếu trả exit code 1. | Đã xong Chương 02. Bước tiếp: Chương 03 · Native Shell trên Windows. |
| 2026-12-24 | 03 · Native Shell trên Windows (`v0.1`) | Hoàn thành Design Tokens (`AdaptiveColor` Light/Dark) và 6 demo Native Shell (`theme_window`, `counter`, `calculator`, `todo`, `file_explorer`, `mini_chat`) kèm kiểm thử tự động `nsh-testing`. | `cargo test -p scratch-ui --test mini_chat_test -- --nocapture` pass (chặn đúng dữ liệu cũ `#general`, render +100 tin mất `13.57ms`, đóng app giải phóng worker về `0`); toàn workspace `24 passed; 0 failed`. | Đã xong Chương 03 (`v0.1`). Bước tiếp: Chương 04 · Giao diện hộp thư với `--seed`. |
| 2026-12-30 | 04.1–04.5 · ViewModel, Atoms, Sidebar, ThreadRow & Virtualized List (`v0.2`) | Xây `display.rs` & `people.rs` (`scratch-ffi`), bộ 5 widget `atoms.rs` (`Icon`, `Avatar`, `Badge`, `Button`, `TextInput`, `SplitView` 3 cột), `sidebar.rs`, `thread_row.rs` (Snooze + 500-char tiếng Việt) và `thread_list.rs` (Virtualized List 10.000 dòng @ 120 FPS). | `cargo test -p scratch-ffi` (3 passed); chạy thành công `atoms_sandbox`, `sidebar_demo`, `thread_row_demo`, `virtual_list_demo` (10.000 dòng chỉ cấp phát ~20–30 cell slots). | Đã cán mốc `v0.2`. Bước tiếp: 04.6–04.8 (HTML Sanitizer & Email Reader). |

## Kết quả đo từ chương 09

| Ngày, máy và build | Dữ liệu | Thao tác | Median | p95 | Ghi chú |
|---|---|---|---|---|---|
