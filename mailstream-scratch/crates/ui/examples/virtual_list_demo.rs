use nsh_core::{element::desktop::window as app_window, prelude::*};
use nsh_platform_windows as platform;
use scratch_engine::model::{Address, MessageEnvelope};
use scratch_engine::provider::MailProvider;
use scratch_engine::seed::SeedProvider;
use scratch_ffi::display::{ThreadRowViewModel, to_thread_row_vm};
use scratch_ui::atoms::button;
use scratch_ui::design::Colors;
use scratch_ui::thread_list::{
    allocated_slot_count, reset_allocated_slot_count, virtual_thread_list,
};
use scratch_ui::thread_row::ThreadRowEvent;

fn main() -> std::process::ExitCode {
    let options = platform::AppOptions {
        title: "Scratch UI · 04.5 Virtualized List (10,000 Rows @ 120 FPS)".to_owned(),
        app_id: "dev.scratch.virtuallist".to_owned(),
        size: (920, 680),
        appearance: platform::Appearance::Light,
        fps: true, // Bật HUD đo FPS để kiểm tra cuộn 10.000 dòng!
        ..Default::default()
    };

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<VirtualListDemoApp>()),
        options,
    )
}

/// Bước nhỏ 2: Lấy 20 dòng từ `SeedProvider` ở Chương 02.
fn build_20_seed_rows() -> Vec<ThreadRowViewModel> {
    let seed = SeedProvider::default();
    let now = 1_734_502_000;
    let mut envs = seed.list_messages("acc-personal").unwrap_or_default();
    envs.extend(seed.list_messages("acc-work").unwrap_or_default());
    envs.sort_by(|a, b| b.date.cmp(&a.date));

    envs.iter()
        .enumerate()
        .map(|(i, env)| to_thread_row_vm(env, (i % 4) + 1, i % 3 == 0, now))
        .collect()
}

/// Bước nhỏ 3: Sinh 10.000 dòng giả để stress-test cuộn 120 FPS & ổn định RAM.
fn build_10k_rows() -> Vec<ThreadRowViewModel> {
    let now = 1_735_000_000;
    (1..=10_000usize)
        .map(|i| {
            let env = MessageEnvelope {
                account_id: if i % 2 == 0 {
                    "acc-personal".into()
                } else {
                    "acc-work".into()
                },
                id: format!("msg-{i:05}"),
                thread_id: format!("thr-{i:05}"),
                from: Address {
                    name: Some(format!("Người gửi #{i}")),
                    email: format!("sender{i}@example.com"),
                },
                to: vec![],
                cc: vec![],
                subject: Some(if i % 5 == 0 {
                    format!("[Perf] Kiểm thử cuộn ảo hóa dòng thứ #{i} ở tốc độ 120 FPS")
                } else {
                    format!("Hội thoại công việc số #{i} — Native Shell Virtualized List")
                }),
                snippet: format!(
                    "Đoạn tóm tắt nội dung email #{i}: chỉ ~20 dòng trong khung nhìn được dựng trên cây UI."
                ),
                date: now - (i as i64 * 45),
                is_unread: i % 3 == 0,
                is_starred: i % 7 == 0,
                labels: vec![],
            };
            to_thread_row_vm(&env, (i % 5) + 1, i % 4 == 0, now)
        })
        .collect()
}

#[component]
pub fn VirtualListDemoApp() -> impl IntoElement {
    let rows = signal(build_20_seed_rows());
    let selected = signal::<Option<(String, String)>>(None);
    let status =
        signal("Đang hiển thị 20 dòng Seed — bấm nút 'Tải 10.000 dòng' để stress-test!".to_owned());

    app_window()
        .id("virtual-list-demo")
        .title("Scratch UI · 04.5 Virtualized List (10,000 Rows)")
        .default_size(size(px(920.0), px(680.0)))
        .content(move || {
            view()
                .flex_1()
                .p(px(14.0))
                .gap(px(12.0))
                .bg(Colors::background())
                // Thanh điều khiển & đo số slot thực tế
                .child(
                    view()
                        .p(px(12.0))
                        .rounded(px(10.0))
                        .bg(Colors::surface())
                        .border_1()
                        .border_color(Colors::border())
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .gap(px(3.0))
                                .child(
                                    text(move || {
                                        let total = rows.with(|r| r.len());
                                        let slots = allocated_slot_count();
                                        format!(
                                            "Tổng dữ liệu trong mảng: {total} thư  |  Số slot UI thực tế cấp phát: {slots}"
                                        )
                                    })
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(Colors::text()),
                                )
                                .child(
                                    text(move || status.get())
                                        .text_size(px(12.0))
                                        .text_color(Colors::muted())
                                        .number_of_lines(1),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .gap(px(8.0))
                                .child(button(None, "20 dòng Seed", false, false, move || {
                                    reset_allocated_slot_count();
                                    selected.set(None);
                                    rows.set(build_20_seed_rows());
                                    status.set("Đã chuyển về 20 dòng từ SeedProvider".into());
                                }))
                                .child(button(None, "Tải 10.000 dòng", true, false, move || {
                                    let t0 = std::time::Instant::now();
                                    reset_allocated_slot_count();
                                    selected.set(None);
                                    let big = build_10k_rows();
                                    let gen_ms = t0.elapsed().as_millis();
                                    rows.set(big);
                                    status.set(format!(
                                        "Đã nạp 10.000 dòng trong {gen_ms}ms — thử kéo thanh cuộn hết cỡ xem FPS!"
                                    ));
                                })),
                        ),
                )
                // Danh sách ảo hóa
                .child(virtual_thread_list(rows, selected, move |ev| match ev {
                    ThreadRowEvent::Select { account_id, id } => {
                        status.set(format!("Đang mở thư: [{account_id}] {id}"));
                        selected.set(Some((account_id, id)));
                    }
                    ThreadRowEvent::ToggleStar { account_id, id } => {
                        rows.update(|list| {
                            if let Some(r) = list
                                .iter_mut()
                                .find(|x| x.account_id == account_id && x.id == id)
                            {
                                r.is_starred = !r.is_starred;
                            }
                        });
                        status.set(format!("Đã đổi sao cho [{account_id}] {id}"));
                    }
                    ThreadRowEvent::ToggleSnooze { account_id, id } => {
                        rows.update(|list| {
                            if let Some(r) = list
                                .iter_mut()
                                .find(|x| x.account_id == account_id && x.id == id)
                            {
                                r.snoozed_until = if r.snoozed_until.is_some() {
                                    None
                                } else {
                                    Some("8:00 AM".into())
                                };
                            }
                        });
                        status.set(format!("Đã đổi Snooze cho [{account_id}] {id}"));
                    }
                }))
        })
}
