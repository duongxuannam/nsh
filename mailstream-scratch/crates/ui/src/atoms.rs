use nsh_base::input;
use nsh_core::prelude::*;
use scratch_ffi::display::AvatarBadge;

use crate::design::{Colors, adaptive, argb};

/// Bộ icon SVG vector gọn nhẹ dùng xuyên suốt hộp thư.
pub mod icons {
    pub const INBOX: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M19 3H5c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2V5c0-1.1-.9-2-2-2zm0 16H5v-3h3.56c.69 1.19 1.97 2 3.45 2s2.75-.81 3.45-2H19v3zm0-5h-4.99c0 1.1-.9 2-2 2s-2-.9-2-2H5V5h14v9z"/></svg>"#;
    pub const STAR: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M22 9.24l-7.19-.62L12 2 9.19 8.63 2 9.24l5.46 4.73L5.82 21 12 17.27 18.18 21l-1.63-7.03L22 9.24zM12 15.4l-3.76 2.27 1-4.28-3.32-2.88 4.38-.38L12 6.1l1.71 4.04 4.38.38-3.32 2.88 1 4.28L12 15.4z"/></svg>"#;
    pub const STAR_FILL: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M12 17.27L18.18 21l-1.64-7.03L22 9.24l-7.19-.61L12 2 9.19 8.63 2 9.24l5.46 4.73L5.82 21z"/></svg>"#;
    pub const SEND: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z"/></svg>"#;
    pub const ARCHIVE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M20.54 5.23l-1.39-1.68C18.88 3.21 18.47 3 18 3H6c-.47 0-.88.21-1.16.55L3.46 5.23C3.17 5.57 3 6.02 3 6.5V19c0 1.1.9 2 2 2h14c1.1 0 2-.9 2-2V6.5c0-.48-.17-.93-.46-1.27zM12 17.5L6.5 12H10v-2h4v2h3.5L12 17.5zM5.12 5l.81-1h12l.94 1H5.12z"/></svg>"#;
    pub const DELETE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M6 19c0 1.1.9 2 2 2h8c1.1 0 2-.9 2-2V7H6v12zM19 4h-3.5l-1-1h-5l-1 1H5v2h14V4z"/></svg>"#;
    pub const ATTACH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M16.5 6v11.5c0 2.21-1.79 4-4 4s-4-1.79-4-4V5c0-1.38 1.12-2.5 2.5-2.5s2.5 1.12 2.5 2.5v10.5c0 .55-.45 1-1 1s-1-.45-1-1V6H10v9.5c0 1.38 1.12 2.5 2.5 2.5s2.5-1.12 2.5-2.5V5c0-2.21-1.79-4-4-4S7 2.79 7 5v12.5c0 3.04 2.46 5.5 5.5 5.5s5.5-2.46 5.5-5.5V6h-1.5z"/></svg>"#;
    pub const SEARCH: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M15.5 14h-.79l-.28-.27A6.471 6.471 0 0 0 16 9.5 6.5 6.5 0 1 0 9.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0C7.01 14 5 11.99 5 9.5S7.01 5 9.5 5 14 7.01 14 9.5 11.99 14 9.5 14z"/></svg>"#;
    pub const EDIT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M3 17.25V21h3.75L17.81 9.94l-3.75-3.75L3 17.25zM20.71 7.04a.996.996 0 0 0 0-1.41l-2.34-2.34a.996.996 0 0 0-1.41 0l-1.83 1.83 3.75 3.75 1.83-1.83z"/></svg>"#;
    pub const CLOCK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M11.99 2C6.47 2 2 6.48 2 12s4.47 10 9.99 10C17.52 22 22 17.52 22 12S17.52 2 11.99 2zM12 20c-4.42 0-8-3.58-8-8s3.58-8 8-8 8 3.58 8 8-3.58 8-8 8zm.5-13H11v6l5.25 3.15.75-1.23-4.5-2.67z"/></svg>"#;
}

/// 1. Atom `Icon`: Chuyển chuỗi XML SVG sang data URI có `currentColor` và nhuộm màu theo theme.
pub fn svg_icon(raw_svg: &str, size_pt: f32, color: AdaptiveColor) -> Svg {
    let body = if raw_svg.contains("fill=") {
        raw_svg.to_owned()
    } else {
        raw_svg.replacen("<svg ", "<svg fill=\"currentColor\" ", 1)
    };
    let uri = format!("data:image/svg+xml,{}", body.replace('#', "%23"));
    svg(uri).w(px(size_pt)).h(px(size_pt)).text_color(color)
}

/// 2. Atom `Avatar`: Vòng tròn hiển thị 1–2 chữ cái đầu với màu nền cố định từ `AvatarBadge` (hoặc ảnh URL nếu có).
pub fn avatar(badge: &AvatarBadge, image_url: Option<&str>, size_pt: f32) -> View {
    let font_size = (size_pt * 0.40).clamp(10.0, 18.0);
    let bg = AdaptiveColor::new(argb(badge.color_argb), argb(badge.color_argb));

    let circle = view()
        .w(px(size_pt))
        .h(px(size_pt))
        .rounded_full()
        .bg(bg)
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .overflow_hidden();

    if let Some(url) = image_url.filter(|u| !u.is_empty()) {
        circle.child(image(url.to_owned()).w(px(size_pt)).h(px(size_pt)))
    } else {
        circle.child(
            text(badge.initials.clone())
                .text_size(px(font_size))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(adaptive(0xFFFFFFFF, 0xFFFFFFFF))
                .number_of_lines(1),
        )
    }
}

/// 3a. Atom `Badge` (Unread count): Viên thuốc đếm số thư chưa đọc.
pub fn unread_badge(count: usize) -> View {
    view()
        .min_w(px(20.0))
        .h(px(20.0))
        .px(px(6.0))
        .rounded_full()
        .bg(Colors::accent())
        .items_center()
        .justify_center()
        .child(
            text(format!("{count}"))
                .text_size(px(11.0))
                .font_weight(FontWeight::BOLD)
                .text_color(Colors::on_accent())
                .number_of_lines(1),
        )
}

/// 3b. Atom `Badge` (Tag/Label màu): Nhãn phân loại như `[Billing]`, `INBOX`, `Waiting`.
pub fn tag_badge(label: impl Into<SharedString>, bg: AdaptiveColor, fg: AdaptiveColor) -> View {
    view()
        .px(px(7.0))
        .py(px(2.0))
        .rounded(px(5.0))
        .bg(bg)
        .items_center()
        .justify_center()
        .child(
            text(label.into())
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg)
                .number_of_lines(1),
        )
}

/// 4a. Atom `Button`: Có đủ trạng thái `primary`, `hover`, `active` (nhấn giữ) và `disabled`.
pub fn button(
    icon_svg: Option<&str>,
    label: impl Into<SharedString>,
    primary: bool,
    disabled: bool,
    on_press: impl Fn() + 'static,
) -> View {
    let fg = if primary {
        Colors::on_accent()
    } else {
        Colors::text()
    };
    let bg = if primary {
        Colors::accent()
    } else {
        Colors::surface()
    };

    let mut btn = view()
        .h(px(32.0))
        .px(px(12.0))
        .rounded(px(8.0))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .bg(bg)
        .role(AccessibilityRole::Button)
        .when(!primary, |v| v.border_1().border_color(Colors::border()));

    if disabled {
        btn = btn.opacity(0.45);
    } else {
        btn = btn
            .cursor(Cursor::Pointer)
            .focusable(true)
            .when(primary, |v| {
                v.hover(|s| s.opacity(0.90)).active(|s| s.opacity(0.80))
            })
            .when(!primary, |v| {
                v.hover(|s| s.bg(Colors::hover()))
                    .active(|s| s.bg(Colors::pressed()))
            })
            .on_press(on_press);
    }

    if let Some(raw) = icon_svg {
        btn = btn.child(svg_icon(raw, 15.0, fg));
    }

    btn.child(
        text(label.into())
            .text_size(px(13.0))
            .font_weight(if primary {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .text_color(fg)
            .number_of_lines(1),
    )
}

/// 4b. Atom `TextInput`: Ô nhập văn bản chuẩn hóa (có thể kèm icon kính lúp ở đầu).
pub fn text_input(
    leading_icon: Option<&str>,
    placeholder: &'static str,
    value_fn: impl Fn() -> String + 'static,
    on_change: impl Fn(String) + 'static,
    on_submit: impl Fn(String) + 'static,
) -> View {
    let mut box_row = view()
        .h(px(34.0))
        .px(px(10.0))
        .rounded(px(8.0))
        .bg(Colors::surface())
        .border_1()
        .border_color(Colors::border())
        .flex_row()
        .items_center()
        .gap(px(6.0));

    if let Some(raw) = leading_icon {
        box_row = box_row.child(svg_icon(raw, 15.0, Colors::muted()));
    }

    box_row.child(
        input()
            .flex_1()
            .h(px(30.0))
            .text_size(px(13.0))
            .text_color(Colors::text())
            .placeholder_color(Colors::placeholder_hsla)
            .placeholder(placeholder)
            .value(value_fn)
            .on_change(move |v: &str| on_change(v.to_owned()))
            .on_submit(move |v: &str| on_submit(v.to_owned())),
    )
}

/// Thanh vách ngăn kéo đổi độ rộng 1 cột (nhấp đúp reset về `default_w`).
fn column_splitter(width_sig: Signal<f32>, min_w: f32, max_w: f32, default_w: f32) -> View {
    let drag_start = signal::<Option<(f32, f32)>>(None);
    let hovered = signal(false);

    view()
        .w(px(8.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .cursor(Cursor::ColResize)
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(move |e: &PressEvent| {
            if e.clicks >= 2 {
                width_sig.set(default_w);
            }
        })
        .claim_touches(TouchClaim::on_start())
        .on_responder_grant(move |e: &ResponderEvent| {
            drag_start.set(Some((width_sig.get_untracked(), e.page.x.0)));
        })
        .on_responder_move(move |e: &ResponderEvent| {
            if let Some((start_w, start_x)) = drag_start.get_untracked() {
                width_sig.set((start_w + (e.page.x.0 - start_x)).clamp(min_w, max_w));
            }
        })
        .on_responder_release(move |_: &ResponderEvent| drag_start.set(None))
        .child(view().w(px(2.0)).h(px(36.0)).rounded_full().bg(move || {
            if hovered.get() {
                Colors::accent()
            } else {
                Colors::border()
            }
        }))
}

/// 5. Atom `SplitView` 3 cột: `left` (Sidebar) | splitter 1 | `middle` (ThreadList) | splitter 2 | `right` (Reader).
pub fn split_view_3(
    left_w: Signal<f32>,
    mid_w: Signal<f32>,
    left: View,
    middle: View,
    right: View,
) -> View {
    view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .flex_row()
        .child(
            view()
                .w(move || px(left_w.get()))
                .flex_shrink_0()
                .overflow_hidden()
                .child(left),
        )
        .child(column_splitter(left_w, 150.0, 320.0, 210.0))
        .child(
            view()
                .w(move || px(mid_w.get()))
                .flex_shrink_0()
                .overflow_hidden()
                .child(middle),
        )
        .child(column_splitter(mid_w, 240.0, 520.0, 340.0))
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .child(right),
        )
}
