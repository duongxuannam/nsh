use std::collections::HashMap;
use std::rc::Rc;

use nsh_core::prelude::*;
use scratch_engine::model::Account;

use crate::atoms::{button, icons, svg_icon, unread_badge};
use crate::design::{Colors, adaptive};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MailboxKind {
    Inbox,
    Starred,
    Sent,
    Drafts,
    Archive,
    Trash,
}

impl MailboxKind {
    pub const ALL: [Self; 6] = [
        Self::Inbox,
        Self::Starred,
        Self::Sent,
        Self::Drafts,
        Self::Archive,
        Self::Trash,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Inbox => "Inbox",
            Self::Starred => "Starred",
            Self::Sent => "Sent",
            Self::Drafts => "Drafts",
            Self::Archive => "Archive",
            Self::Trash => "Trash",
        }
    }

    pub fn icon_svg(self) -> &'static str {
        match self {
            Self::Inbox => icons::INBOX,
            Self::Starred => icons::STAR,
            Self::Sent => icons::SEND,
            Self::Drafts => icons::EDIT,
            Self::Archive => icons::ARCHIVE,
            Self::Trash => icons::DELETE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickFilter {
    All,
    UnreadOnly,
    HasAttachment,
}

impl QuickFilter {
    pub const ALL: [Self; 3] = [Self::All, Self::UnreadOnly, Self::HasAttachment];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Tất cả",
            Self::UnreadOnly => "Chưa đọc",
            Self::HasAttachment => "Đính kèm",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccountScope {
    AllAccounts,
    Single(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SidebarEvent {
    SelectMailbox(MailboxKind),
    SelectAccount(AccountScope),
    SelectQuickFilter(QuickFilter),
    Compose,
}

fn account_dot_color(idx: usize) -> AdaptiveColor {
    const DOTS: [(u32, u32); 4] = [
        (0xFF007AFF, 0xFF0A84FF), // xanh dương
        (0xFF34C759, 0xFF30D158), // xanh lá
        (0xFFFF9500, 0xFFFF9F0A), // cam
        (0xFFAF52DE, 0xFFBF5AF2), // tím
    ];
    let (l, d) = DOTS[idx % DOTS.len()];
    adaptive(l, d)
}

/// Dựng cột Sidebar trái: Nút Compose, Tài khoản, 6 Hộp thư và Bộ lọc nhanh.
pub fn sidebar_view(
    accounts: Vec<Account>,
    active_account: Signal<AccountScope>,
    active_mailbox: Signal<MailboxKind>,
    active_filter: Signal<QuickFilter>,
    unread_counts: Signal<HashMap<MailboxKind, usize>>,
    on_event: impl Fn(SidebarEvent) + 'static,
) -> View {
    let emit: Rc<dyn Fn(SidebarEvent)> = Rc::new(on_event);
    let emit_compose = Rc::clone(&emit);

    // 1. Hàng chọn "Tất cả tài khoản" + từng tài khoản con
    let emit_all_acc = Rc::clone(&emit);
    let all_acc_row = view()
        .test_id("acc-all")
        .px(px(10.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .cursor(Cursor::Pointer)
        .bg(move || {
            if active_account.get() == AccountScope::AllAccounts {
                Colors::hover()
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .hover(|s| s.bg(Colors::hover()))
        .on_press(move || emit_all_acc(SidebarEvent::SelectAccount(AccountScope::AllAccounts)))
        .child(
            text("Mọi tài khoản (Unified)")
                .text_size(px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Colors::text())
                .number_of_lines(1),
        );

    let account_rows = accounts.into_iter().enumerate().map(|(idx, acc)| {
        let acc_id = acc.id.clone();
        let acc_id_check = acc_id.clone();
        let label = acc.display_name.unwrap_or_else(|| acc.email.clone());
        let emit_acc = Rc::clone(&emit);
        let tid = format!("acc-{}", acc.id);

        view()
            .test_id(&tid)
            .px(px(10.0))
            .py(px(7.0))
            .rounded(px(8.0))
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .cursor(Cursor::Pointer)
            .bg(move || {
                if active_account.get() == AccountScope::Single(acc_id_check.clone()) {
                    Colors::hover()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .hover(|s| s.bg(Colors::hover()))
            .on_press(move || {
                emit_acc(SidebarEvent::SelectAccount(AccountScope::Single(
                    acc_id.clone(),
                )))
            })
            .child(
                view()
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded_full()
                    .bg(account_dot_color(idx)),
            )
            .child(
                text(label)
                    .flex_1()
                    .text_size(px(12.5))
                    .text_color(Colors::text())
                    .number_of_lines(1),
            )
    });

    // 2. Danh sách 6 hộp thư (Inbox, Starred, Sent, Drafts, Archive, Trash)
    let mailbox_rows = MailboxKind::ALL.into_iter().map(|kind| {
        let emit_mb = Rc::clone(&emit);
        let tid = format!("mailbox-{}", kind.label().to_lowercase());

        view()
            .test_id(&tid)
            .h(px(34.0))
            .px(px(10.0))
            .rounded(px(8.0))
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .cursor(Cursor::Pointer)
            .bg(move || {
                if active_mailbox.get() == kind {
                    Colors::accent()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .hover(move |s| {
                if active_mailbox.get_untracked() == kind {
                    s
                } else {
                    s.bg(Colors::hover())
                }
            })
            .on_press(move || emit_mb(SidebarEvent::SelectMailbox(kind)))
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(9.0))
                    .child(dynamic(move || {
                        let selected = active_mailbox.get() == kind;
                        let fg = if selected {
                            Colors::on_accent()
                        } else {
                            Colors::text()
                        };
                        let svg_raw = if kind == MailboxKind::Starred && selected {
                            icons::STAR_FILL
                        } else {
                            kind.icon_svg()
                        };
                        Some(svg_icon(svg_raw, 16.0, fg))
                    }))
                    .child(
                        text(kind.label())
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                if active_mailbox.get() == kind {
                                    Colors::on_accent()
                                } else {
                                    Colors::text()
                                }
                            }),
                    ),
            )
            .child(dynamic(move || {
                let cnt = unread_counts.get().get(&kind).copied().unwrap_or(0);
                if cnt > 0 {
                    Some(unread_badge(cnt))
                } else {
                    None
                }
            }))
    });

    // 3. Bộ lọc nhanh (Tất cả / Chưa đọc / Đính kèm)
    let filter_pills = QuickFilter::ALL.into_iter().map(|qf| {
        let emit_qf = Rc::clone(&emit);
        view()
            .px(px(8.0))
            .py(px(5.0))
            .rounded(px(6.0))
            .cursor(Cursor::Pointer)
            .border_1()
            .border_color(move || {
                if active_filter.get() == qf {
                    Colors::accent()
                } else {
                    Colors::border()
                }
            })
            .bg(move || {
                if active_filter.get() == qf {
                    Colors::hover()
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .on_press(move || emit_qf(SidebarEvent::SelectQuickFilter(qf)))
            .child(
                text(qf.label())
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(Colors::text()),
            )
    });

    view()
        .flex_1()
        .p(px(12.0))
        .gap(px(14.0))
        .rounded(px(12.0))
        .bg(Colors::surface())
        .border_1()
        .border_color(Colors::border())
        // Nút Compose trên cùng
        .child(button(
            Some(icons::EDIT),
            "Compose (C)",
            true,
            false,
            move || emit_compose(SidebarEvent::Compose),
        ))
        .child(
            scroll().flex_1().child(
                view()
                    .gap(px(14.0))
                    // Nhóm Hộp thư
                    .child(
                        view()
                            .gap(px(3.0))
                            .child(
                                text("HỘP THƯ")
                                    .px(px(6.0))
                                    .pb(px(4.0))
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(Colors::muted()),
                            )
                            .child(mailbox_rows),
                    )
                    // Nhóm Lọc nhanh
                    .child(
                        view()
                            .gap(px(6.0))
                            .child(
                                text("BỘ LỌC NHANH")
                                    .px(px(6.0))
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(Colors::muted()),
                            )
                            .child(
                                view()
                                    .flex_row()
                                    .flex_wrap()
                                    .gap(px(6.0))
                                    .child(filter_pills),
                            ),
                    )
                    // Nhóm Tài khoản
                    .child(
                        view()
                            .gap(px(3.0))
                            .child(
                                text("TÀI KHOẢN")
                                    .px(px(6.0))
                                    .pb(px(4.0))
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(Colors::muted()),
                            )
                            .child(all_acc_row)
                            .child(account_rows),
                    ),
            ),
        )
}
