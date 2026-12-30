use nsh_core::{element::desktop::window as app_window, prelude::*};
use nsh_platform_windows as platform;
use scratch_engine::model::{Address, MessageEnvelope};
use scratch_ffi::display::{ThreadRowViewModel, to_thread_row_vm};
use scratch_ui::atoms::button;
use scratch_ui::design::Colors;
use scratch_ui::thread_row::{ThreadRowEvent, thread_row_view};

fn main() -> std::process::ExitCode {
    let options = platform::AppOptions {
        title: "Scratch UI · 04.4 ThreadRow Demo".to_owned(),
        app_id: "dev.scratch.threadrow".to_owned(),
        size: (860, 620),
        appearance: platform::Appearance::Light,
        ..Default::default()
    };

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<ThreadRowDemoApp>()),
        options,
    )
}

fn sample_rows() -> Vec<ThreadRowViewModel> {
    let now = 1_735_000_000;
    let long_vn = "Thông báo khẩn cấp về kiến trúc hệ thống đồng bộ email đa luồng — ".repeat(10);

    let cases = vec![
        // 1. Chưa đọc + có [Tag] + 4 thư trong luồng + có file đính kèm + gắn sao
        (
            MessageEnvelope {
                account_id: "acc-personal".into(),
                id: "m-1".into(),
                thread_id: "t-1".into(),
                from: Address {
                    name: Some("Dương Xuân Nam".into()),
                    email: "nam@gmail.com".into(),
                },
                to: vec![],
                cc: vec![],
                subject: Some("Re: [Billing] Hóa đơn dịch vụ Cloud tháng 12".into()),
                snippet: "Vui lòng kiểm tra file PDF đính kèm trước thứ Sáu tuần này.".into(),
                date: now - 600,
                is_unread: true,
                is_starred: true,
                labels: vec![],
            },
            4,
            true,
        ),
        // 2. Subject RỖNG (None) + 1 thư đơn lẻ (ẩn số đếm) + không đính kèm
        (
            MessageEnvelope {
                account_id: "acc-personal".into(),
                id: "m-2".into(),
                thread_id: "t-2".into(),
                from: Address {
                    name: None,
                    email: "alice@example.com".into(),
                },
                to: vec![],
                cc: vec![],
                subject: None,
                snippet: "Thư này cố tình bỏ trống tiêu đề để kiểm tra fallback (No subject)."
                    .into(),
                date: now - 86_400,
                is_unread: false,
                is_starred: false,
                labels: vec![],
            },
            1,
            false,
        ),
        // 3. Subject tiếng Việt DÀI > 500 KÝ TỰ (kiểm tra không đẩy bay cột giờ/ngôi sao!)
        (
            MessageEnvelope {
                account_id: "acc-work".into(),
                id: "m-3".into(),
                thread_id: "t-3".into(),
                from: Address {
                    name: Some("Nguyễn Thị Minh Anh".into()),
                    email: "minhanh@company.vn".into(),
                },
                to: vec![],
                cc: vec![],
                subject: Some(long_vn),
                snippet: "Đoạn xem trước tiếng Việt có emoji 🚀🦀 kiểm tra cắt 1 dòng gọn gàng."
                    .into(),
                date: now - 300_000,
                is_unread: true,
                is_starred: false,
                labels: vec![],
            },
            12,
            true,
        ),
    ];

    cases
        .into_iter()
        .map(|(env, cnt, att)| to_thread_row_vm(&env, cnt, att, now))
        .collect()
}

#[component]
pub fn ThreadRowDemoApp() -> impl IntoElement {
    let rows = signal(sample_rows());
    let opened_id = signal::<Option<(String, String)>>(None);
    let last_action = signal(
        "Chưa có thao tác — thử click Ngôi sao rồi quan sát 'Thư đang mở' không bị đổi!".to_owned(),
    );
    let is_dark = signal(false);

    app_window()
        .id("thread-row-demo")
        .title("Scratch UI · 04.4 ThreadRow Demo")
        .default_size(size(px(860.0), px(620.0)))
        .content(move || {
            view()
                .flex_1()
                .p(px(18.0))
                .gap(px(14.0))
                .bg(Colors::background())
                // Thanh trạng thái trên cùng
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
                        .gap(px(12.0))
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .gap(px(4.0))
                                .child(
                                    text(move || match opened_id.get() {
                                        Some((acc, id)) => format!("Thư đang mở (Selected): [{acc}] {id}"),
                                        None => "Thư đang mở (Selected): (Chưa mở thư nào)".to_owned(),
                                    })
                                    .text_size(px(13.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(Colors::text()),
                                )
                                .child(
                                    text(move || last_action.get())
                                        .text_size(px(12.0))
                                        .text_color(Colors::muted())
                                        .number_of_lines(1),
                                ),
                        )
                        .child(button(None, "Đổi Light / Dark", false, false, move || {
                            let next = !is_dark.get_untracked();
                            is_dark.set(next);
                            set_color_scheme(if next { Appearance::Dark } else { Appearance::Light });
                        })),
                )
                // Danh sách các ThreadRow mẫu
                .child(
                    scroll().flex_1().child(
                        view().gap(px(8.0)).child(dynamic(move || {
                            let cur_opened = opened_id.get();
                            rows.get()
                                .into_iter()
                                .map(|vm| {
                                    let is_sel = cur_opened
                                        .as_ref()
                                        .is_some_and(|(a, i)| a == &vm.account_id && i == &vm.id);

                                    thread_row_view(&vm, is_sel, move |ev| match ev {
                                        ThreadRowEvent::Select { account_id, id } => {
                                            last_action.set(format!("Click thân dòng -> mở thư [{account_id}] {id}"));
                                            opened_id.set(Some((account_id, id)));
                                        }
                                        ThreadRowEvent::ToggleStar { account_id, id } => {
                                            rows.update(|list| {
                                                if let Some(r) = list.iter_mut().find(|x| x.account_id == account_id && x.id == id) {
                                                    r.is_starred = !r.is_starred;
                                                }
                                            });
                                            last_action.set(format!("Click Ngôi sao [{account_id}] {id} (Thư đang mở giữ nguyên!)"));
                                        }
                                        ThreadRowEvent::ToggleSnooze { account_id, id } => {
                                            rows.update(|list| {
                                                if let Some(r) = list.iter_mut().find(|x| x.account_id == account_id && x.id == id) {
                                                    r.snoozed_until = if r.snoozed_until.is_some() {
                                                        None
                                                    } else {
                                                        Some("Tomorrow 8:00 AM".to_owned())
                                                    };
                                                }
                                            });
                                            last_action.set(format!("Toggle Snooze [{account_id}] {id}"));
                                        }
                                    })
                                    .into_element()
                                })
                                .collect::<Vec<AnyElement>>()
                        })),
                    ),
                )
        })
}
