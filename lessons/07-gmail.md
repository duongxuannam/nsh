# 07 · Gmail chỉ đọc

Bắt đầu bằng OAuth và đồng bộ một tài khoản kiểm thử.

## 07.1 · Lưu trữ Token bảo mật trên Windows (`keychain.rs`, `tokens.rs`)
- **Tham khảo:** `mailstream/Engine/src/keychain.rs`, `Engine/src/tokens.rs`
- [ ] Tạo trait `SecretStore` (`save`, `load`, `delete`) để sau này dễ mở rộng sang macOS Keychain / Linux / iOS.
- [ ] Implement bản Windows dùng **DPAPI** (`CryptProtectData` / `CryptUnprotectData` qua `windows-sys`) lưu blob đã mã hóa vào thư mục app data cục bộ.
- [ ] Viết struct `OAuthToken` (access_token, refresh_token, expires_at) và hàm kiểm tra sắp hết hạn.
- [ ] **Tiêu chí hoàn thành:** Unit test mã hóa một chuỗi bí mật, ghi ra file, đọc lại giải mã khớp nguyên bản (và file trên đĩa không chứa plaintext).

## 07.2 · Luồng đăng nhập OAuth2 Loopback (`oauth.rs`)
- **Tham khảo:** `mailstream/Engine/src/oauth.rs`
- [ ] Tạo cặp **PKCE** (`code_verifier`, `code_challenge` SHA-256 base64url) và `state` ngẫu nhiên.
- [ ] Mở một TCP/HTTP listener tạm thời trên `127.0.0.1:0` (cổng ngẫu nhiên) để hứng `/callback?code=...&state=...`.
- [ ] Mở trình duyệt mặc định của Windows tới URL đăng nhập Google (hoặc Microsoft).
- [ ] Kiểm tra `state`, từ chối callback sai hoặc lặp. Chỉ sau khi hợp lệ mới lấy `code`, gọi token endpoint đổi lấy `access_token` + `refresh_token`, lưu vào `keychain.rs`.
- [ ] Implement hàm `refresh_access_token` tự động làm mới khi token hết hạn.
- [ ] **Tiêu chí hoàn thành:** Chạy `scratch-cli login google` (với OAuth Client ID của bạn) -> đăng nhập trên trình duyệt -> nhận token và lưu được vào DPAPI.

## 07.3 · Kiểm tra đăng nhập

- [ ] Cấu hình OAuth desktop, tài khoản thử, quyền đọc và callback loopback. Kiểm tra khi người dùng từ chối.
- [ ] Giả lập timeout, state sai và callback lặp. Xác nhận listener đóng và token cũ vẫn hợp lệ nếu phiên mới thất bại.
- [ ] Cho hai request gặp token hết hạn. Chỉ refresh một lần. Nếu quyền bị thu hồi, hiển thị yêu cầu đăng nhập lại.

## 07.4 · Kết nối Provider thật — Gmail REST API & Gmail IMAP (`gmail/`)
- **Tham khảo:** `mailstream/Engine/src/gmail/`
- [ ] Tạo `GmailProvider` với `reqwest`. Dùng HTTP giả lập trước, sau đó thử trên tài khoản kiểm thử.
- [ ] Tải danh sách message ID ban đầu (`messages.list`) + tải batch metadata (`messages.get?format=metadata`).
- [ ] Tải nội dung chi tiết (`format=full` hoặc `raw`) khi người dùng mở thư.
- [ ] **Incremental Sync** dùng `history.list(startHistoryId)` để chỉ lấy thay đổi mới.
- [ ] Chuẩn bị test giả lập cho chương 08 về các thao tác triage: Archive (bỏ label `INBOX`), Trash, Star, Mark Read/Unread.
- [ ] *(Mở rộng)* Implement **Gmail IMAP** (`async-imap` + `tokio-rustls`): hỗ trợ `IMAP IDLE` (nhận báo thư mới gần như tức thì) và tìm kiếm server không tốn quota REST API.
- [ ] **Tiêu chí hoàn thành:** Chạy `scratch-cli sync` kéo được hộp thư Gmail thật vào `mail.db`.

## 07.5 · Nối luồng đăng nhập & Đa tài khoản
- [ ] Nối nút `Add Google Account` (Microsoft ở chương 09) trong Settings vào `oauth.rs` -> mở trình duyệt -> nhận token -> tự động chạy initial sync -> hiện tiến trình trên UI.

## 07.6 · Đồng bộ tăng dần

- [ ] Thử hộp thư ba trang và trang rỗng. Lưu checkpoint sau khi ghi dữ liệu thành công.
- [ ] Dừng sau trang hai rồi chạy tiếp. So sánh với lần đồng bộ từ đầu.
- [ ] Giả lập lịch sử hết hiệu lực. Đồng bộ lại và giữ bản nháp local.
- [ ] Thử phản hồi 429 và lỗi mạng. Kiểm tra giới hạn retry, tiến trình và nút thử lại.

## Bài kiểm tra cuối chương

- [ ] Đọc thư thật, mở lại từ cache khi offline rồi nhận thay đổi mới khi có mạng.

**Tự giải thích** — Nếu ghi checkpoint trước dữ liệu rồi crash thì có thể mất gì?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md) · [Chương tiếp theo](08-actions.md)
