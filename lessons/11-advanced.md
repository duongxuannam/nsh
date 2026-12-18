# 11 · AI, đồng bộ thiết bị và mobile

Chọn từng nhánh độc lập sau bản Windows. Bắt đầu với dữ liệu tổng hợp.

## 11.1 · AI Triage cục bộ & Smart Bundles
- **Tham khảo:** `mailstream/Engine/src/tagging.rs`, `Engine/src/tagsync.rs`, `Engine/src/bundle.rs`
- [ ] Tự động phân loại thư vào các nhóm: `People`, `Notifications`, `Newsletters`, `Invitations`, và trạng thái `Waiting on you`.
- [ ] Kết nối model LLM chạy cục bộ (như Ollama / `llama.cpp` / `omp`) để phân loại mà không gửi nội dung email ra ngoài.
- [ ] Đồng bộ 2 chiều nhãn phân loại với Gmail Labels / Outlook Categories.

## 11.2 · Đồng bộ P2P mã hóa giữa các thiết bị (`iroh`)
- **Tham khảo:** `mailstream/Engine/src/sync_node.rs`, `Engine/src/peer_sync.rs`, `Engine/src/device_sync.rs`, `Engine/src/peer_mail.rs`, `Engine/src/account_sync.rs`
- [ ] Dựng node `iroh` + `iroh-docs` + `iroh-gossip` để ghép nối 2 thiết bị bằng mã mời (`sync_invite.rs`).
- [ ] Đồng bộ E2EE cấu hình, `trusted_senders`, AI tags và chia sẻ trực tiếp body email giữa các máy để tiết kiệm API quota.
- [ ] Mã hóa refresh token theo khóa X25519 của từng thiết bị (`curve25519-dalek`).

## 11.3 · CloudDrop & Push Relay (Cloudflare Workers)
- **Tham khảo:** `mailstream/SyncDrop/`, `mailstream/Push/`, `Engine/src/cloud_drop.rs`, `Engine/src/push.rs`
- [ ] Hiểu & tự dựng `SyncDrop` worker (mã hóa AES-256-GCM + BLAKE3 ở client trước khi gửi) để 2 máy không online cùng lúc vẫn đồng bộ được.
- [ ] Hiểu & tự dựng `Push` relay (WebSocket qua `tokio-tungstenite` + FCM) phục vụ đánh thức thiết bị di động.

## 11.4 · Android

- [ ] Đọc NSH/android và NSH/build-apk.sh. Xác định phần dùng chung và phần cần adapter hệ điều hành.
- [ ] Chạy màn hình seed trên emulator. Kiểm tra xoay màn hình, background và resume.
- [ ] Nếu dùng UniFFI cho Kotlin, thử một hàm trả danh sách thư, lỗi và hủy tác vụ trước khi mở rộng.

## 11.5 · iOS

- [ ] Trên macOS có Xcode, kiểm tra cấu hình UniFFI và sinh Swift binding cho một API thử nghiệm.
- [ ] Mở một thread mẫu trên simulator. Đo vòng đời đối tượng khi đóng Reader và kiểm tra callback sau khi hủy.

## Bài kiểm tra cuối chương

- [ ] AI có bộ mẫu gắn nhãn để đối chiếu. P2P thử ghép, thu hồi, mất mạng và đồng bộ lại. Worker thử hai máy online lệch giờ. Với mobile, ghi riêng nền tảng đã chạy được.

**Tự giải thích** — Khi thu hồi thiết bị, dữ liệu nào còn nằm trên máy đó và bạn kiểm chứng điều gì được?

[Kế hoạch](../PLAN.md) · [Nhật ký](../PROGRESS.md)
