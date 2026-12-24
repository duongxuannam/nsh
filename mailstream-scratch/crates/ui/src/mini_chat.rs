use nsh_base::input;
use nsh_core::{element::desktop::window as app_window, prelude::*};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::oneshot;

use crate::design::Colors;

/// Đếm số worker tải nền đang còn sống (để kiểm chứng về 0 khi đóng cửa sổ).
static ACTIVE_WORKERS: AtomicUsize = AtomicUsize::new(0);

pub fn active_worker_count() -> usize {
    ACTIVE_WORKERS.load(Ordering::SeqCst)
}

struct WorkerGuard;
impl Drop for WorkerGuard {
    fn drop(&mut self) {
        let rem = ACTIVE_WORKERS.fetch_sub(1, Ordering::SeqCst) - 1;
        print!("[cleanup] Worker nền kết thúc (còn sống: {rem})");
    }
}

struct ListenerGuard(u64);
impl Drop for ListenerGuard {
    fn drop(&mut self) {
        println!(
            "[cleanup] Listener UI cho request #{} được giải phóng",
            self.0
        );
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMsg {
    pub id: u64,
    pub room: String,
    pub author: String,
    pub text: String,
}

/// Giả lập tải lịch sử phòng ở background thread:
/// `#general` cố tình chậm (450ms), `#rust` nhanh (60ms), `#native-shell` vừa (180ms).
fn fetch_room_in_background(room: String, req_id: u64) -> oneshot::Receiver<Vec<ChatMsg>> {
    let (tx, rx) = oneshot::channel();
    ACTIVE_WORKERS.fetch_add(1, Ordering::SeqCst);

    std::thread::spawn(move || {
        let _guard = WorkerGuard;
        let delay_ms: u64 = match room.as_str() {
            "general" => 450,
            "native-shell" => 180,
            _ => 60, // "rust"
        };

        // Chia nhỏ giấc ngủ để phát hiện ngay khi cửa sổ UI đóng (`tx.is_closed()`)
        let step_ms = 30u64;
        let mut waited = 0u64;
        while waited < delay_ms {
            if tx.is_closed() {
                println!("[cleanup] Cửa sổ đóng giữa chừng -> hủy sớm tải #{room} (req #{req_id})");
                return;
            }
            let chunk = step_ms.min(delay_ms - waited);
            std::thread::sleep(Duration::from_millis(chunk));
            waited += chunk;
        }

        let history = vec![
            ChatMsg {
                id: req_id * 1000 + 1,
                room: room.clone(),
                author: "System".to_owned(),
                text: format!("Chào mừng tới #{room}"),
            },
            ChatMsg {
                id: req_id * 1000 + 2,
                room: room.clone(),
                author: "Alice".to_owned(),
                text: format!("Tin nhắn lịch sử của phòng #{room} (độ trễ {delay_ms}ms)"),
            },
        ];
        let _ = tx.send(history);
    });

    rx
}

#[component]
pub fn MiniChatApp() -> impl IntoElement {
    let rooms = ["general", "rust", "native-shell"];
    let active_room = signal("rust".to_owned());
    let loading = signal(false);
    let latest_req_id = signal(0u64);
    let messages = signal::<Vec<ChatMsg>>(Vec::new());
    let draft = signal(String::new());
    let next_msg_id = signal(900_000u64);

    let load_room = move |room_name: String| {
        let my_req = latest_req_id.get_untracked().wrapping_add(1);
        latest_req_id.set(my_req);
        active_room.set(room_name.clone());
        loading.set(true);
        messages.set(Vec::new());

        let rx = fetch_room_in_background(room_name.clone(), my_req);

        spawn(async move {
            let _listener_guard = ListenerGuard(my_req);
            let Ok(fetched) = rx.await else {
                return;
            };

            // CHỐT CHẶN QUAN TRỌNG: Kiểm tra mã yêu cầu & phòng hiện tại trước khi cập nhật UI!
            if latest_req_id.get_untracked() != my_req || active_room.get_untracked() != room_name {
                println!(
                    "[stale] Bỏ qua dữ liệu cũ của #{room_name} (req #{my_req}), phòng hiện tại là #{}",
                    active_room.get_untracked()
                );
                return;
            }

            messages.set(fetched);
            loading.set(false);
        });
    };

    // Tải phòng mặc định ban đầu
    load_room("rust".to_owned());

    let send_chat = move || {
        let content = draft.get_untracked().trim().to_owned();
        if content.is_empty() {
            return;
        }
        let id = next_msg_id.get_untracked();
        next_msg_id.set(id + 1);
        let room = active_room.get_untracked();
        messages.update(|list| {
            list.push(ChatMsg {
                id,
                room,
                author: "Bạn".to_owned(),
                text: content,
            });
        });
        draft.set(String::new());
    };

    let add_100 = move || {
        let room = active_room.get_untracked();
        let base = next_msg_id.get_untracked();
        next_msg_id.set(base + 100);
        messages.update(|list| {
            for i in 1..=100u64 {
                list.push(ChatMsg {
                    id: base + i,
                    room: room.clone(),
                    author: "Bot".to_owned(),
                    text: format!("Batch tin nhắn #{i}"),
                });
            }
        });
    };

    app_window()
        .id("mini-chat")
        .title("Scratch UI · Mini Chat")
        .default_size(size(px(880.0), px(560.0)))
        .content(move || {
            view()
                .flex_1()
                .p(px(14.0))
                .gap(px(12.0))
                .flex_row()
                .bg(Colors::background())
                // Cột trái: Danh sách phòng chat
                .child(
                    view()
                        .w(px(210.0))
                        .flex_shrink_0()
                        .p(px(12.0))
                        .gap(px(6.0))
                        .rounded(px(12.0))
                        .bg(Colors::surface())
                        .border_1()
                        .border_color(Colors::border())
                        .child(
                            text("PHÒNG CHAT")
                                .text_size(px(11.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(Colors::muted()),
                        )
                        .child(rooms.into_iter().map(|r| {
                            let r_str = r.to_owned();
                            let r_check = r_str.clone();
                            let tid = format!("room-{r}");
                            let hint = match r {
                                "general" => "#general (450ms)",
                                "native-shell" => "#native-shell (180ms)",
                                _ => "#rust (60ms)",
                            };
                            view()
                                .test_id(&tid)
                                .px(px(10.0))
                                .py(px(8.0))
                                .rounded(px(8.0))
                                .cursor(Cursor::Pointer)
                                .bg(move || {
                                    if active_room.get() == r_check {
                                        Colors::accent()
                                    } else {
                                        AdaptiveColor::TRANSPARENT
                                    }
                                })
                                .on_press(move || load_room(r_str.clone()))
                                .child(
                                    text(hint)
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(move || {
                                            if active_room.get() == r {
                                                Colors::on_accent()
                                            } else {
                                                Colors::text()
                                            }
                                        }),
                                )
                        })),
                )
                // Cột phải: Lịch sử tin nhắn + Ô nhập
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .min_h(px(0.0))
                        .rounded(px(12.0))
                        .bg(Colors::surface())
                        .border_1()
                        .border_color(Colors::border())
                        .overflow_hidden()
                        // Header phòng + nút +100 tin
                        .child(
                            view()
                                .h(px(46.0))
                                .px(px(14.0))
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .border_b_1()
                                .border_color(Colors::border())
                                .child(
                                    text(move || {
                                        let r = active_room.get();
                                        if loading.get() {
                                            format!("Đang tải #{r}...")
                                        } else {
                                            format!("Phòng #{r} ({} tin)", messages.get().len())
                                        }
                                    })
                                    .text_size(px(14.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(Colors::text()),
                                )
                                .child(
                                    view()
                                        .test_id("add-100")
                                        .px(px(12.0))
                                        .py(px(6.0))
                                        .rounded(px(7.0))
                                        .bg(Colors::accent())
                                        .cursor(Cursor::Pointer)
                                        .on_press(add_100)
                                        .child(
                                            text("+100 tin")
                                                .text_size(px(12.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(Colors::on_accent()),
                                        ),
                                ),
                        )
                        // Danh sách tin nhắn
                        .child(
                            scroll()
                                .flex_1()
                                .child(view().p(px(12.0)).gap(px(8.0)).child(dynamic(move || {
                                    messages
                                        .get()
                                        .into_iter()
                                        .map(|m| {
                                            view()
                                                .key(format!("msg-{}", m.id))
                                                .p(px(10.0))
                                                .rounded(px(8.0))
                                                .bg(Colors::background())
                                                .border_1()
                                                .border_color(Colors::border())
                                                .gap(px(2.0))
                                                .child(
                                                    text(m.author)
                                                        .text_size(px(11.5))
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(Colors::muted()),
                                                )
                                                .child(
                                                    text(m.text)
                                                        .text_size(px(13.5))
                                                        .text_color(Colors::text()),
                                                )
                                                .into_element()
                                        })
                                        .collect::<Vec<AnyElement>>()
                                }))),
                        )
                        // Ô nhập chat (vẫn gõ bình thường ngay cả khi đang tải nền!)
                        .child(
                            view()
                                .p(px(10.0))
                                .flex_row()
                                .gap(px(8.0))
                                .border_t_1()
                                .border_color(Colors::border())
                                .child(
                                    input()
                                        .flex_1()
                                        .h(px(34.0))
                                        .px(px(10.0))
                                        .rounded(px(8.0))
                                        .bg(Colors::background())
                                        .border_1()
                                        .border_color(Colors::border())
                                        .text_size(px(13.0))
                                        .text_color(Colors::text())
                                        .placeholder_color(Colors::placeholder_hsla)
                                        .placeholder("Gõ tin nhắn ngay cả khi đang tải phòng...")
                                        .value(move || draft.get())
                                        .on_change(move |v: &str| draft.set(v.to_owned()))
                                        .on_submit(move |_: &str| send_chat()),
                                ),
                        ),
                )
        })
}
