# 08 · Daemon, thao tác và gửi thư

Dùng mock cho các lỗi gửi. Chỉ thử gửi thật tới hộp thư kiểm thử do bạn kiểm soát.

## 08.1 · Daemon, hàng đợi và CLI

Tham khảo `Engine/src/daemon.rs`, `polling.rs`, `control.rs`, `commands.rs`. Dùng SeedProvider để kiểm tra độc lập.

- [ ] Tạo Tokio runtime duy nhất cho daemon. Thử khởi động rồi dừng ngay.
- [ ] Tách worker nền, giả lập thao tác kéo dài một giây và kiểm tra UI vẫn nhận phím.
- [ ] Định nghĩa Command có account_id, request_id và loại thao tác.
- [ ] Định nghĩa Event thành công, thất bại và tiến độ. Kiểm tra JSON hai chiều.
- [ ] Dùng channel có giới hạn. Thử đóng receiver khi worker đang gửi.
- [ ] Tạo polling timer. Đảm bảo hai lần sync cùng tài khoản không chạy chồng nhau.
- [ ] Ghi thay đổi local và action vào cùng transaction. Thử dừng tiến trình ngay sau commit.
- [ ] Phân biệt lỗi tạm thời và vĩnh viễn. Kiểm tra backoff bằng đồng hồ giả.
- [ ] Gộp hai lần đổi star theo trạng thái đích. Với send chưa rõ kết quả, đối soát trước khi thử lại.
- [ ] Mở Windows Named Pipe `\\.\pipe\mailstream-scratch`. Kiểm tra client ngắt kết nối.
- [ ] Xử lý JSON từng dòng, trả lỗi cho lệnh sai và tiếp tục nhận lệnh tiếp theo.
- [ ] Nối `status`, `login`, `sync` và `mail watch` dạng NDJSON. Thử hai client cùng lúc.
- [ ] Kiểm tra `mail list --unread --limit 20`, `mail show <thread_id> --html`, `mail search "invoice"` trên dữ liệu giả.
- [ ] Nối `mail archive <id>`, `mail star <id>`, `mail read <id>`. Đối chiếu kết quả với UI.
- [ ] Dừng có kiểm soát, đóng pipe và mở lại. Chỉ xử lý các action còn chờ.

## 08.2 · Nối hành động Triage & Soạn/Gửi thư thật
- [ ] Nối `e`, `s`, `u`, `Trash` từ UI vào **Optimistic Update + Outbox Queue** (thấy hiệu ứng ngay + hiện thanh Toast `"Archived — Undo"`).
- [ ] Nối nút `Send` trong `ui-compose`: đóng gói MIME message chuẩn RFC (`multipart/alternative` + `multipart/mixed` cho file đính kèm), hỗ trợ **Undo Send** 5 giây rồi gửi thật qua Gmail API (Graph ở chương 09).

## 08.3 · Kiểm tra gửi và hoàn tác

- [ ] Dùng clock giả để Undo ở giây thứ tư. Kiểm tra provider chưa nhận yêu cầu và nháp còn nguyên.
- [ ] Khởi động lại trong thời gian chờ gửi. Kiểm tra deadline lưu bền và chỉ một worker nhận việc.
- [ ] Giả lập server đã nhận thư nhưng client timeout. Đánh dấu chưa xác định, đối soát trước khi gửi lại.
- [ ] Kiểm tra MIME bằng cách parse lại thư có tiếng Việt, ảnh và file. Đối chiếu người nhận, bảo vệ danh sách Bcc.
- [ ] Thử lỗi quyền khi archive. Hiển thị lý do và khôi phục trạng thái khi thao tác thất bại.

## Bài kiểm tra cuối chương

- [ ] Archive offline, khởi động lại rồi online. Kiểm tra trạng thái ở CLI và UI. Thử Undo Send và xác nhận một lần gửi thành công.

**Tự giải thích** — Vì sao retry đặt trạng thái star và retry gửi thư cần xử lý khác nhau?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](09-release.md)
