use nsh_core::{element::desktop::window as app_window, prelude::*};
use nsh_platform_windows as platform;
use scratch_engine::model::Address;
use scratch_ffi::display::avatar_for;
use scratch_ui::atoms::{
    avatar, button, icons, split_view_3, svg_icon, tag_badge, text_input, unread_badge,
};
use scratch_ui::design::{Colors, adaptive};

fn main() -> std::process::ExitCode {
    let options = platform::AppOptions {
        title: "Scratch UI · 04.2 Atoms Sandbox".to_owned(),
        app_id: "dev.scratch.atoms".to_owned(),
        size: (1040, 640),
        appearance: platform::Appearance::Light,
        ..Default::default()
    };

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<AtomsSandboxApp>()),
        options,
    )
}

fn demo_card(title_text: &'static str, body: View) -> View {
    view()
        .flex_1()
        .p(px(14.0))
        .gap(px(12.0))
        .rounded(px(12.0))
        .bg(Colors::surface())
        .border_1()
        .border_color(Colors::border())
        .child(
            text(title_text)
                .text_size(px(13.0))
                .font_weight(FontWeight::BOLD)
                .text_color(Colors::muted()),
        )
        .child(body)
}

#[component]
pub fn AtomsSandboxApp() -> impl IntoElement {
    let left_w = signal(210.0f32);
    let mid_w = signal(340.0f32);
    let search_q = signal(String::new());
    let clicks = signal(0u32);
    let is_dark = signal(false);

    let av_nam = avatar_for(&Address {
        name: Some("Dương Xuân Nam".into()),
        email: "nam@gmail.com".into(),
    });
    let av_alice = avatar_for(&Address {
        name: Some("Alice Nguyen".into()),
        email: "alice@company.com".into(),
    });

    // Cột 1: Icons & Avatars
    let col_left = demo_card(
        "1. CỘT TRÁI (Icons & Avatars)",
        view()
            .gap(px(12.0))
            .child(
                view()
                    .flex_row()
                    .gap(px(10.0))
                    .items_center()
                    .child(svg_icon(icons::INBOX, 20.0, Colors::accent()))
                    .child(svg_icon(icons::STAR_FILL, 20.0, Colors::star()))
                    .child(svg_icon(icons::ARCHIVE, 20.0, Colors::text()))
                    .child(svg_icon(icons::DELETE, 20.0, Colors::muted()))
                    .child(svg_icon(icons::ATTACH, 20.0, Colors::text())),
            )
            .child(
                view()
                    .flex_row()
                    .gap(px(10.0))
                    .items_center()
                    .child(avatar(&av_nam, None, 36.0))
                    .child(avatar(&av_alice, None, 36.0)),
            )
            .child(button(
                None,
                "Đổi Light / Dark",
                false,
                false,
                move || {
                    let next = !is_dark.get_untracked();
                    is_dark.set(next);
                    set_color_scheme(if next {
                        Appearance::Dark
                    } else {
                        Appearance::Light
                    });
                },
            )),
    );

    // Cột 2: TextInput & Badges
    let col_mid = demo_card(
        "2. CỘT GIỮA (TextInput & Badges)",
        view()
            .gap(px(12.0))
            .child(text_input(
                Some(icons::SEARCH),
                "Tìm kiếm thư (copy/paste, chọn chữ)...",
                move || search_q.get(),
                move |v| search_q.set(v),
                move |_| {},
            ))
            .child(
                text(move || format!("Đang gõ: '{}'", search_q.get()))
                    .text_size(px(12.5))
                    .text_color(Colors::muted()),
            )
            .child(
                view()
                    .flex_row()
                    .gap(px(8.0))
                    .items_center()
                    .child(unread_badge(12))
                    .child(tag_badge(
                        "Billing",
                        adaptive(0x1F0066CC, 0x334DA3FF),
                        Colors::accent(),
                    ))
                    .child(tag_badge(
                        "Waiting on you",
                        adaptive(0x26F5A623, 0x33FFB800),
                        Colors::star(),
                    )),
            ),
    );

    // Cột 3: Buttons (Primary, Secondary, Disabled)
    let col_right = demo_card(
        "3. CỘT PHẢI (Buttons: Hover / Active / Disabled)",
        view()
            .gap(px(12.0))
            .child(
                view()
                    .flex_row()
                    .gap(px(8.0))
                    .items_center()
                    .child(button(
                        Some(icons::SEND),
                        "Gửi thư (Primary)",
                        true,
                        false,
                        move || clicks.update(|n| *n += 1),
                    ))
                    .child(button(
                        Some(icons::ARCHIVE),
                        "Archive (Secondary)",
                        false,
                        false,
                        move || clicks.update(|n| *n += 1),
                    ))
                    .child(button(
                        Some(icons::DELETE),
                        "Disabled",
                        false,
                        true,
                        move || clicks.update(|n| *n += 999), // Không bao giờ nổ khi disabled!
                    )),
            )
            .child(
                text(move || {
                    format!(
                        "Số lần bấm nút hợp lệ: {} | Cột trái: {:.0}px · Cột giữa: {:.0}px",
                        clicks.get(),
                        left_w.get(),
                        mid_w.get()
                    )
                })
                .text_size(px(13.0))
                .text_color(Colors::text()),
            ),
    );

    app_window()
        .id("atoms-sandbox")
        .title("Scratch UI · 04.2 Atoms Sandbox")
        .default_size(size(px(1040.0), px(640.0)))
        .content(move || {
            view()
                .flex_1()
                .p(px(14.0))
                .bg(Colors::background())
                .child(split_view_3(
                    left_w,
                    mid_w,
                    col_left.clone(),
                    col_mid.clone(),
                    col_right.clone(),
                ))
        })
}
