# 04 · Giao diện hộp thư với --seed

Dựng ba cột trên dữ liệu cố định. Dùng NSH làm chuẩn, các đường dẫn GPUI chỉ dùng để đối chiếu hành vi.

## 04.1 · Thiết kế State Snapshot & ViewModel (`display.rs`, `people.rs`)
- **Tham khảo:** `mailstream/FFI/src/display.rs`, `FFI/src/people.rs`
- [ ] Định nghĩa các struct tối ưu cho việc render (ngày giờ đã format sẵn kiểu `"10:42 AM"` / `"Yesterday"`, danh sách gợi ý liên hệ `people.rs`).

## 04.2 · Các Component nguyên tử (Atoms)
- **Tham khảo:** `mailstream/GPUI/src/controls.rs`, `GPUI/src/icons.rs`
- [ ] Tự code từng widget cơ bản và test hiển thị trên 1 màn hình sandbox:
  - `Icon` (load từ SVG).
  - `Avatar` (vòng tròn hiển thị ảnh hoặc 2 chữ cái đầu).
  - `Badge` (số lượng thư chưa đọc, nhãn/tag màu).
  - `Button` (hover, active, disabled) & `TextInput` (nhập chữ, chọn text, copy/paste).
  - `SplitView` (chia 3 cột có thể kéo thanh ngăn để đổi độ rộng).

## 04.3 · Component Sidebar (`ui-sidebar`)
- **Tham khảo:** `mailstream/NSH/src/ui/`
- [ ] Dựng cột trái gồm: danh sách Account, các hộp thư (`Inbox`, `Starred`, `Sent`, `Drafts`, `Archive`, `Trash`), bộ lọc nhanh và nút `Compose`.
- [ ] Click vào mục nào thì highlight mục đó và bắn ra sự kiện `SelectMailbox(Mailbox)`.

## 04.4 · ThreadRow từ file trống

- [ ] Đọc NSH/crates/mail/src/list.rs sau lần tự dựng đầu tiên. Tạo thread_row.rs và dữ liệu mẫu trong crate ui.
- [ ] Dựng container ngang, avatar, cột nội dung và cột thời gian. Dùng chữ đầu khi chưa có ảnh.
- [ ] Hiển thị người gửi, subject và snippet. Thử subject rỗng, dài 500 ký tự và tiếng Việt.
- [ ] Thêm icon sao, số thư và đính kèm. Kiểm tra từng tổ hợp ẩn/hiện.
- [ ] Phân biệt unread, hover và selected ở cả hai theme. Thử scale 100%, 125%, 150% và 200%.
- [ ] Phát sự kiện chọn theo ID. Click sao chỉ đổi sao, không mở thư.
- [ ] Tự thêm snooze từ yêu cầu hành vi rồi giải thích phần state cần thay đổi.

## 04.5 · Component Thread Row & Virtualized List (`ui-mail`)
- **Tham khảo:** `mailstream/NSH/crates/mail/`
- [ ] **Bước nhỏ 1:** Thiết kế **1 dòng Thread Row** duy nhất (Avatar, Tên người gửi in đậm nếu chưa đọc, Thời gian, Tiêu đề, 1 dòng Snippet, icon Ngôi sao / Đính kèm / Số thư trong luồng).
- [ ] **Bước nhỏ 2:** Hiển thị danh sách 20 dòng dữ liệu giả, hỗ trợ hover, click chọn dòng.
- [ ] **Bước nhỏ 3 (Quan trọng cho 120 FPS):** Nâng cấp lên **Virtualized List** — chỉ render ~20 dòng đang nằm trong khung nhìn (viewport) dù mảng dữ liệu có **10.000 dòng giả**.
- [ ] **Tiêu chí hoàn thành:** Cuộn danh sách 10.000 dòng giả mượt mà, không giật lag, bộ nhớ ổn định.

## 04.6 · Bộ làm sạch HTML Email & Chặn Tracking (`mail_html.rs`, `html_page.rs`)
- **Tham khảo:** `mailstream/FFI/src/mail_html.rs`, `FFI/src/html_page.rs`
- [ ] Xóa toàn bộ `<script>`, `<iframe>`, `on*` event handlers độc hại.
- [ ] **Chặn ảnh từ xa (Remote Image Blocking):** mặc định thay `src="https://..."` bằng placeholder (hoặc chặn qua CSP) nếu người gửi chưa nằm trong danh sách `trusted_senders`.
- [ ] Thay thế các đường dẫn `cid:...` bằng ảnh đính kèm nội bộ đã cache.
- [ ] Bọc nội dung vào template HTML hỗ trợ Dark/Light mode, tự điều chỉnh font & độ rộng khung nhìn.
- [ ] **Tiêu chí hoàn thành:** Unit test đưa email HTML chứa `<script>` và tracking pixel 1x1 -> đầu ra sạch hoàn toàn.

## 04.7 · Kiểm tra Reader

- [ ] Dùng HTML mẫu chứa srcset, ảnh CSS, liên kết và cid. Theo dõi request khi mở thư, mặc định số request ra ngoài phải bằng 0.
- [ ] Chọn Load once, mở lại rồi thử với người gửi khác. Quyền tải ảnh phải đúng phạm vi.
- [ ] Kiểm tra renderer khi HTML lỗi hoặc quá lớn. Hiển thị text dự phòng và giữ phím điều hướng hoạt động.

## 04.8 · Component Email Reader (`ui-reader`)
- **Tham khảo:** `mailstream/NSH/crates/reader/`, `GPUI/src/webview.rs`, `GPUI/src/blitz_body.rs`
- [ ] **Bước nhỏ 1:** Dựng phần Header của cuộc hội thoại (Tiêu đề lớn, nút Archive/Trash/Reply/Star, danh sách nhãn).
- [ ] **Bước nhỏ 2:** Dựng danh sách các thư trong cùng Thread (thư cũ thu gọn thành 1 dòng, bấm vào sẽ mở rộng; thư mới nhất tự động mở).
- [ ] **Bước nhỏ 3:** Nhúng trình hiển thị HTML (HTML renderer / WebView2 sandbox trên Windows) để render nội dung HTML từ `crates/ffi` ở chương 04.
- [ ] **Bước nhỏ 4:** Thêm thanh thông báo `"Remote images blocked — [Load once] [Always trust sender]"` và thanh hiển thị file đính kèm.

## 04.9 · Bàn phím (Keyboard-First) & Thanh tìm kiếm
- **Tham khảo:** `mailstream/NSH/crates/core/src/shortcuts.rs`
- [ ] Gắn hệ thống phím tắt toàn cục:
  - `j` / `k` (hoặc `↓` / `↑`): di chuyển chọn thread.
  - `e`: Archive, `Backspace`/`#`: Trash, `s`: Star, `u`: Toggle Read/Unread.
  - `r`: Reply, `a`: Reply All, `f`: Forward, `c`: Compose.
  - `/` hoặc `Ctrl+F`: focus thanh tìm kiếm; `Esc`: đóng overlay/quay lại.
- [ ] Dựng thanh Search Bar với kết quả lọc tức thì trên dữ liệu giả.

## 04.10 · Chuyển đổi HTML $\leftrightarrow$ Markdown (`html_markdown.rs`)
- **Tham khảo:** `mailstream/FFI/src/html_markdown.rs`
- [ ] Hỗ trợ dán nội dung HTML vào khung soạn thảo thành Markdown gọn gàng, và render Markdown thành HTML đẹp khi gửi thư.

## 04.11 · Component Soạn thư (`ui-compose`)
- **Tham khảo:** `mailstream/NSH/crates/compose/`, `GPUI/src/compose.rs`
- [ ] Dựng khung Compose / Reply nổi (hoặc cột bên phải): các ô `To`, `Cc`, `Bcc` (có dropdown gợi ý địa chỉ), `Subject`, khung soạn nội dung Markdown, danh sách file đính kèm (kéo thả hoặc chọn file), nút `Send` và `Discard`.

## 04.12 · Bản nháp

- [ ] Kiểm tra To, Cc, Bcc và địa chỉ lỗi trước khi bật Send.
- [ ] Thử Reply All với chính mình và địa chỉ trùng. Kiểm tra danh sách người nhận.
- [ ] Thêm, gỡ file rồi giả lập file bị di chuyển. Giữ nội dung nháp khi đọc file thất bại.
- [ ] Cho Send ghi vào hộp thư giả. Kiểm tra Discard và khôi phục focus.

## 04.13 · Cửa sổ Cài đặt (`ui-settings`)
- **Tham khảo:** `mailstream/NSH/crates/settings/`
- [ ] Dựng cửa sổ/tab Settings: danh sách tài khoản đã kết nối, nút `Add Google Account` / `Add Microsoft Account`, (nút Microsoft dùng mock đến chương 09), chọn Theme, bật/tắt thông báo OTP, quản lý `Trusted Senders`.

## 04.14 · Gộp toàn bộ UI chạy hoàn chỉnh với `--seed`
- [ ] Ghép 3 cột: `Sidebar` + `ThreadList` + `Reader` + `Compose` + `Settings` thành 1 ứng dụng duy nhất.
- [ ] Chạy thử toàn bộ tương tác người dùng trên dữ liệu `SeedProvider` (bấm đọc, archive, tìm kiếm, soạn thư giả, đổi theme).
- [ ] **Tiêu chí hoàn thành:** Có một bản demo UI hoàn chỉnh, mượt mà, không còn lỗi layout hay crash trước khi chạm vào mạng.

## Bài kiểm tra cuối chương

- [ ] Chạy scratch-ui với --seed, mở thư bằng j/k, tìm kiếm, archive và soạn thư giả. Thử danh sách trống và lỗi tải.

**Tự giải thích** — Khi danh sách đổi thứ tự, điều gì giữ Reader gắn đúng hội thoại?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](05-database.md)
