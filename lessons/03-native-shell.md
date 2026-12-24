# 03 · Native Shell trên Windows

Dùng nsh-core và nsh-platform-windows theo phiên bản trong NSH/Cargo.toml. Đặt từng demo trong crates/ui/examples và chạy bằng cargo run -p scratch-ui --example counter sau khi đặt tên package scratch-ui.

## 03.1 · Cửa sổ trống & Hệ thống Theme (`ui-core`)
- **Tham khảo:** `mailstream/NSH/src/main.rs`, `NSH/crates/core/`, `NSH/crates/core/src/design.rs`
- [x] Mở được 1 cửa sổ Native trên Windows, có tiêu đề, resize mượt, hỗ trợ DPI cao (HiDPI).
- [x] Xây dựng bảng màu **Design Tokens** (Light mode + Dark mode: background, surface, border, text primary/secondary, accent) và chuyển đổi nóng được.
- [x] **Tiêu chí hoàn thành:** Cửa sổ mở tức thì, bấm phím tắt đổi Light/Dark mode mượt mà.

## 03.2 · Counter và Calculator

- [x] Mở ví dụ counter, ghi log khi tạo và đóng cửa sổ. Xác nhận tiến trình thoát sau khi đóng.
- [x] Vẽ cây UI gồm nhãn và nút. Theo dõi một click qua event loop đến cập nhật state và repaint.
- [x] Thêm Reset. Kiểm tra đếm đúng sau 10 lần nhấn và khi resize.
- [x] Tạo calculator với hàng, cột, padding và alignment. Thử chiều rộng tối thiểu.
- [x] Hỗ trợ nhập phím số, Enter, Backspace. Kiểm tra tab order và phép chia cho 0.

## 03.3 · Todo List và File Explorer

- [x] Viết Todo List có thêm, sửa, xóa theo ID ổn định. Xóa dòng giữa và kiểm tra focus.
- [x] Thử bộ gõ tiếng Việt, chọn chữ, copy/paste và Esc khi đang nhập.
- [x] Chia File Explorer giả thành sidebar và danh sách. Kéo vách ngăn ở ba mức DPI.
- [x] Thêm scrolling và clipping. Kiểm tra click phần dòng chỉ hiện một nửa.
- [x] Thêm hiệu ứng đóng mở sidebar, thử đổi hướng giữa chừng và kiểm tra chiều rộng cuối.

## 03.4 · Mini Chat

- [x] Tải lịch sử giả ở background, cập nhật UI qua sự kiện trên luồng giao diện.
- [x] Đổi phòng khi lịch sử cũ chưa về. Chỉ hiển thị dữ liệu của phòng hiện tại.
- [x] Đóng cửa sổ trong khi tải. Kiểm tra task và listener được giải phóng.
- [x] Dùng nsh-testing theo ví dụ trong repo để kiểm tra chọn phòng. Đo thời gian render khi thêm 100 tin. *(Render +100 tin mất `13.57ms` ở debug profile)*

## Bài kiểm tra cuối chương

- [x] Chạy từng demo. Mini Chat vẫn nhận phím khi tải và không hiện nhầm phòng.

**Tự giải thích** — Điều gì kích hoạt repaint và task nào còn sống sau khi đóng cửa sổ?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](04-mail-ui.md)
