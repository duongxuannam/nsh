use std::collections::HashMap;

use nsh_core::{element::desktop::window as app_window, prelude::*};
use nsh_platform_windows as platform;
use scratch_engine::provider::MailProvider;
use scratch_engine::seed::SeedProvider;
use scratch_ui::design::Colors;
use scratch_ui::sidebar::{AccountScope, MailboxKind, QuickFilter, SidebarEvent, sidebar_view};

fn main() -> std::process::ExitCode {
    let options = platform::AppOptions {
        title: "Scratch UI · 04.3 Sidebar Demo".to_owned(),
        app_id: "dev.scratch.sidebar".to_owned(),
        size: (820, 580),
        appearance: platform::Appearance::Light,
        ..Default::default()
    };

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<SidebarDemoApp>()),
        options,
    )
}

#[component]
pub fn SidebarDemoApp() -> impl IntoElement {
    let seed = SeedProvider::default();
    let accounts = seed.accounts().unwrap_or_default();

    let active_account = signal(AccountScope::AllAccounts);
    let active_mailbox = signal(MailboxKind::Inbox);
    let active_filter = signal(QuickFilter::All);

    let mut initial_counts = HashMap::new();
    initial_counts.insert(MailboxKind::Inbox, 10);
    initial_counts.insert(MailboxKind::Drafts, 2);
    let unread_counts = signal(initial_counts);

    let event_log = signal(vec!["Khởi tạo Sidebar — đang ở Inbox".to_owned()]);

    app_window()
        .id("sidebar-demo")
        .title("Scratch UI · 04.3 Sidebar Demo")
        .default_size(size(px(820.0), px(580.0)))
        .content(move || {
            let accs = accounts.clone();
            let sb = sidebar_view(
                accs,
                active_account,
                active_mailbox,
                active_filter,
                unread_counts,
                move |ev| {
                    let line = format!("Sự kiện phát ra: {ev:?}");
                    println!("{line}");
                    match &ev {
                        SidebarEvent::SelectMailbox(m) => active_mailbox.set(*m),
                        SidebarEvent::SelectAccount(a) => active_account.set(a.clone()),
                        SidebarEvent::SelectQuickFilter(f) => active_filter.set(*f),
                        SidebarEvent::Compose => {}
                    }
                    event_log.update(|log| log.insert(0, line));
                },
            );

            view()
                .flex_1()
                .p(px(14.0))
                .gap(px(14.0))
                .flex_row()
                .bg(Colors::background())
                .child(view().w(px(230.0)).flex_shrink_0().child(sb))
                .child(
                    view()
                        .flex_1()
                        .p(px(16.0))
                        .gap(px(10.0))
                        .rounded(px(12.0))
                        .bg(Colors::surface())
                        .border_1()
                        .border_color(Colors::border())
                        .child(
                            text("Nhật ký sự kiện từ Sidebar (mới nhất ở trên)")
                                .text_size(px(15.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(Colors::text()),
                        )
                        .child(scroll().flex_1().child(view().gap(px(6.0)).child(dynamic(
                            move || {
                                event_log
                                    .get()
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, msg)| {
                                        view()
                                            .key(format!("ev-{i}-{msg}"))
                                            .p(px(8.0))
                                            .rounded(px(6.0))
                                            .bg(Colors::background())
                                            .child(
                                                text(msg)
                                                    .text_size(px(13.0))
                                                    .text_color(Colors::text()),
                                            )
                                            .into_element()
                                    })
                                    .collect::<Vec<AnyElement>>()
                            },
                        )))),
                )
        })
}
