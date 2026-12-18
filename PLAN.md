# Tự xây MailStream bằng Rust và Native Shell

**Bắt đầu tại [00.1 · Cài công cụ Windows](lessons/00-environment.md).** Xem [nhật ký](PROGRESS.md) để tiếp tục buổi gần nhất.

Mục tiêu đầu tiên là tự xây một ứng dụng Windows đọc được email mẫu, tìm kiếm và lưu trạng thái khi mất mạng. Sau đó kết nối Gmail, thêm Outlook và đóng gói bản v1.0. Các chương 10–11 là phần mở rộng.

## Lộ trình

| Chương và bài tập | Sản phẩm cần chạy được |
|---|---|
| [00 · Môi trường Windows](lessons/00-environment.md) | Chạy bản mẫu với dữ liệu giả |
| [01 · Rust qua bài tập email](lessons/01-rust.md) | Tự xử lý dữ liệu và lỗi bất đồng bộ |
| [02 · Workspace, mô hình và dữ liệu giả](lessons/02-architecture.md) | CLI đọc thư từ SeedProvider |
| [03 · Native Shell trên Windows](lessons/03-native-shell.md) | v0.1 · Cửa sổ native và 5 demo |
| [04 · Giao diện hộp thư với --seed](lessons/04-mail-ui.md) | v0.2–0.3 · Danh sách thư và UI ba cột |
| [05 · Lưu trữ, MIME và hội thoại](lessons/05-database.md) | v0.4 · Parser và DB cục bộ |
| [06 · Tích hợp Engine và UI offline](lessons/06-offline.md) | v0.5 · Dùng được khi mất mạng |
| [07 · Gmail chỉ đọc](lessons/07-gmail.md) | v0.6 · Đồng bộ và đọc Gmail |
| [08 · Daemon, thao tác và gửi thư](lessons/08-actions.md) | v0.7–0.8 · Gửi, hoàn tác và đồng bộ nền |
| [09 · Đa tài khoản, kiểm thử và phát hành Windows](lessons/09-release.md) | v0.9–1.0 · Outlook và bản Windows |
| [10 · Calendar và Chat](lessons/10-calendar-chat.md) | Mở rộng lịch và chat |
| [11 · AI, đồng bộ thiết bị và mobile](lessons/11-advanced.md) | Mở rộng độc lập theo nhu cầu |

## Cách học mỗi buổi

1. Chọn một ô trong chương đang học. Viết trước kết quả mong đợi và một ca lỗi.
2. Tự triển khai trong [mailstream-scratch](mailstream-scratch/). Các đường dẫn tham khảo như Engine/src tính từ [repo mẫu](mailstream/). Dùng [GitHub](https://github.com/taooceros/mailstream) để đối chiếu khi cần.
3. Chạy test liên quan hoặc thao tác trực tiếp trên UI. Với bài UI, kiểm tra cả bàn phím và cửa sổ nhỏ. Sửa lỗi rồi chạy lại.
4. Đánh dấu ô trong chương sau khi tự giải thích được kết quả. Ghi lệnh, bằng chứng và bài tiếp theo vào nhật ký. Cuối chương, làm bài kiểm tra từ dữ liệu mới.

## Kiến trúc cần hiểu

- **Ứng dụng NSH** dùng Engine và FFI. UI giữ lựa chọn, focus và trạng thái hiển thị. Engine xử lý thư, lưu trữ và đồng bộ.
- **CLI** gọi Engine trực tiếp trong bài đầu. Từ chương 08, CLI gửi JSON qua Windows Named Pipe đến daemon.
- **Provider** cung cấp thư cho Engine. Dùng SeedProvider trước khi kết nối Gmail và Graph. Dữ liệu giả và tài khoản thật có thư mục lưu riêng.
- **Luồng mở thư** đi từ sự kiện chọn dòng đến Engine, đọc cache hoặc tải body rồi trả kết quả cho Reader. Kiểm tra tài khoản và mã yêu cầu trước khi cập nhật giao diện.

## Khi nào chuyển mốc?

- **Sau chương 06** — Tắt mạng, đọc và archive thư, lưu nháp, khởi động lại rồi đối chiếu dữ liệu.
- **Sau chương 08** — Thử mất mạng, hủy gửi và khôi phục hàng đợi trên tài khoản thử.
- **Sau chương 09** — Chạy bản Windows đóng gói, xác nhận dữ liệu hai tài khoản tách biệt và lưu kết quả đo hiệu năng.
