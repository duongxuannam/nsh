use std::rc::Rc;

use nsh_core::prelude::*;
use scratch_ffi::display::ThreadRowViewModel;

use crate::atoms::{avatar, icons, svg_icon, tag_badge};
use crate::design::{Colors, adaptive};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThreadRowEvent {
    /// Mở đọc hội thoại (click vào thân dòng)
    Select { account_id: String, id: String },
    /// Chỉ bật/tắt ngôi sao, KHÔNG đổi thư đang mở
    ToggleStar { account_id: String, id: String },
    /// Bật/tắt tạm hoãn thư (Snooze)
    ToggleSnooze { account_id: String, id: String },
}

/// Render 1 dòng hội thoại hoàn chỉnh với đầy đủ trạng thái Unread / Hover / Selected / Star / Attach / Count / Snooze.
pub fn thread_row_view(
    vm: &ThreadRowViewModel,
    is_selected: bool,
    on_event: impl Fn(ThreadRowEvent) + 'static,
) -> View {
    let emit: Rc<dyn Fn(ThreadRowEvent)> = Rc::new(on_event);
    let emit_select = Rc::clone(&emit);
    let emit_star = Rc::clone(&emit);
    let emit_snooze = Rc::clone(&emit);

    let acc_sel = vm.account_id.clone();
    let id_sel = vm.id.clone();
    let acc_star = vm.account_id.clone();
    let id_star = vm.id.clone();
    let acc_snz = vm.account_id.clone();
    let id_snz = vm.id.clone();

    let row_key = format!("row-{}-{}", vm.account_id, vm.id);
    let sender_weight = if vm.is_unread {
        FontWeight::BOLD
    } else {
        FontWeight::MEDIUM
    };
    let subject_weight = if vm.is_unread {
        FontWeight::SEMIBOLD
    } else {
        FontWeight::NORMAL
    };

    // Hàng trên của cột giữa: [Chấm Unread] + Người gửi + [Số thư nếu > 1] + [Icon Đính kèm nếu có]
    let mut top_line = view().flex_row().items_center().gap(px(6.0));
    if vm.is_unread {
        top_line = top_line.child(
            view()
                .w(px(7.0))
                .h(px(7.0))
                .rounded_full()
                .flex_shrink_0()
                .bg(Colors::accent()),
        );
    }
    top_line = top_line.child(
        text(vm.sender_label.clone())
            .flex_1()
            .min_w(px(0.0))
            .text_size(px(13.5))
            .font_weight(sender_weight)
            .text_color(Colors::text())
            .number_of_lines(1),
    );
    if vm.message_count > 1 {
        top_line = top_line.child(
            text(format!("{}", vm.message_count))
                .px(px(5.0))
                .py(px(1.0))
                .rounded(px(4.0))
                .bg(Colors::hover())
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(Colors::muted())
                .number_of_lines(1),
        );
    }
    if vm.has_attachments {
        top_line = top_line.child(svg_icon(icons::ATTACH, 14.0, Colors::muted()));
    }

    // Hàng tiêu đề: [Tag nếu có] + Subject (cắt 1 dòng dù dài 500 ký tự!)
    let mut subject_line = view().flex_row().items_center().gap(px(6.0));
    if let Some(tag) = &vm.subject_tag {
        subject_line = subject_line.child(tag_badge(
            tag.clone(),
            adaptive(0x1F0066CC, 0x334DA3FF),
            Colors::accent(),
        ));
    }
    subject_line = subject_line.child(
        text(vm.subject_title.clone())
            .flex_1()
            .min_w(px(0.0))
            .text_size(px(13.0))
            .font_weight(subject_weight)
            .text_color(Colors::text())
            .number_of_lines(1),
    );

    // Cột phải: Ngày giờ (hoặc giờ hẹn Snooze) + nút Snooze + nút Sao
    let is_snoozed = vm.snoozed_until.is_some();
    let time_text = vm
        .snoozed_until
        .clone()
        .unwrap_or_else(|| vm.when_label.clone());
    let time_color = if is_snoozed {
        Colors::star()
    } else if vm.is_unread {
        Colors::accent()
    } else {
        Colors::muted()
    };

    let star_svg = if vm.is_starred {
        icons::STAR_FILL
    } else {
        icons::STAR
    };
    let star_tint = if vm.is_starred {
        Colors::star()
    } else {
        Colors::muted()
    };

    let right_col = view()
        .flex_shrink_0()
        .items_end()
        .justify_between()
        .gap(px(6.0))
        .child(
            text(time_text)
                .text_size(px(11.5))
                .font_weight(if vm.is_unread || is_snoozed {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(time_color)
                .number_of_lines(1),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(2.0))
                // Nút Snooze riêng biệt (không mở thư khi click)
                .child(
                    view()
                        .w(px(26.0))
                        .h(px(26.0))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .cursor(Cursor::Pointer)
                        .hover(|s| s.bg(Colors::hover()))
                        .on_press(move || {
                            emit_snooze(ThreadRowEvent::ToggleSnooze {
                                account_id: acc_snz.clone(),
                                id: id_snz.clone(),
                            });
                        })
                        .child(svg_icon(
                            icons::CLOCK,
                            14.5,
                            if is_snoozed {
                                Colors::star()
                            } else {
                                Colors::muted()
                            },
                        )),
                )
                // Nút Ngôi sao riêng biệt (chỉ đổi sao, KHÔNG mở thư!)
                .child(
                    view()
                        .w(px(26.0))
                        .h(px(26.0))
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .cursor(Cursor::Pointer)
                        .hover(|s| s.bg(Colors::hover()))
                        .on_press(move || {
                            emit_star(ThreadRowEvent::ToggleStar {
                                account_id: acc_star.clone(),
                                id: id_star.clone(),
                            });
                        })
                        .child(svg_icon(star_svg, 15.5, star_tint)),
                ),
        );

    let bg = if is_selected {
        adaptive(0x180066CC, 0x264DA3FF)
    } else {
        Colors::surface()
    };
    let border = if is_selected {
        Colors::accent()
    } else {
        Colors::border()
    };

    view()
        .key(row_key)
        .px(px(12.0))
        .py(px(10.0))
        .rounded(px(10.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .cursor(Cursor::Pointer)
        .when(!is_selected, |v| {
            v.hover(|s| s.bg(Colors::hover()))
                .active(|s| s.bg(Colors::pressed()))
        })
        .on_press(move || {
            emit_select(ThreadRowEvent::Select {
                account_id: acc_sel.clone(),
                id: id_sel.clone(),
            });
        })
        // 1. Avatar bên trái
        .child(avatar(&vm.avatar, None, 38.0))
        // 2. Cột nội dung ở giữa (`.flex_1().min_w(px(0.0))` chặn tràn ngang!)
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap(px(3.0))
                .child(top_line)
                .child(subject_line)
                .child(
                    text(vm.snippet.clone())
                        .text_size(px(12.0))
                        .text_color(Colors::muted())
                        .number_of_lines(1),
                ),
        )
        // 3. Cột thời gian & nút hành động bên phải
        .child(right_col)
}
