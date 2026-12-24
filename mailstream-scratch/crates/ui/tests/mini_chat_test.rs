use std::time::{Duration, Instant};

use nsh_core::element::px;
use nsh_core::prelude::Size;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;
use scratch_ui::mini_chat::{MiniChatApp, active_worker_count};

#[test]
fn test_room_switch_ignores_stale_history_and_measures_100_messages() {
    let mut cfg = EngineConfig::new(Root::of::<MiniChatApp>());
    cfg.viewport = Size {
        width: px(880.0),
        height: px(560.0),
    };

    let mut app = Headless::start(cfg).expect("headless MiniChat starts");
    app.wait_for("Chào mừng tới #rust").expect("initial room loads");

    // 1. Bấm phòng chậm #general (450ms) rồi đổi ngay sang #rust (60ms)
    app.press("id:room-general").expect("click general");
    app.press("id:room-rust").expect("quickly switch back to rust");
    app.wait_for("Chào mừng tới #rust").expect("rust loads quickly");

    // Đợi quá 450ms để phản hồi trễ của #general về -> khẳng định không hiện nhầm #general
    std::thread::sleep(Duration::from_millis(520));
    let texts = app.screen().texts();
    assert!(texts.iter().any(|t| t.contains("Chào mừng tới #rust")));
    assert!(!texts.iter().any(|t| t.contains("Chào mừng tới #general")));

    // 2. Đo thời gian render khi thêm 100 tin nhắn
    let t0 = Instant::now();
    app.press("id:add-100").expect("click +100 messages");
    app.wait_for("Batch tin nhắn #100").expect("100th message renders");
    println!("[bench] Render +100 tin nhắn mất: {:?}", t0.elapsed());

    // 3. Bấm tải #general rồi đóng app ngay -> kiểm tra worker giải phóng về 0
    app.press("id:room-general").expect("start slow load before close");
    drop(app);
    std::thread::sleep(Duration::from_millis(80));
    assert_eq!(active_worker_count(), 0);
}