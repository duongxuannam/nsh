use nsh_core::{element::desktop::window as app_window, prelude::*};
use nsh_platform_windows as platform;
use scratch_ui::design::Colors;

fn main() -> std::process::ExitCode {
    let options = platform::AppOptions {
        title: "Mailstream Scratch v0.1 — Theme".to_owned(),
        app_id: "dev.scratch.mailstream".to_owned(),
        size: (900, 600),
        appearance: platform::Appearance::Light,
        fps: true, // Bật thử HUD đo FPS gốc của NSH
        ..Default::default()
    };

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<ThemeDemoApp>()),
        options,
    )
    .into()
}

#[component]
pub fn ThemeDemoApp() -> impl IntoElement {
    let is_dark = signal(false);

    let toggle_theme = move || {
        let next = !is_dark.get_untracked();
        is_dark.set(next);
        set_color_scheme(if next {
            Appearance::Dark
        } else {
            Appearance::Light
        });
    };

    // Phím tắt `T` hoặc `Ctrl+T` để đổi nóng Light / Dark mode
    on_key("t", move |_| toggle_theme());
    on_key("mod+t", move |_| toggle_theme());

    app_window()
        .id("main")
        .title("Mainstream ")
        .default_size(size(px(900.0), px(600.0)))
        .content(move || {
            view()
                .flex_1()
                .p(px(32.0))
                .gap(px(16.0))
                .bg(Colors::background())
                .border_1()
                .border_color(Colors::border())
                .child(
                    text("Hello")
                        .text_size(px(20.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(Colors::text()),
                )
                .child(
                    text(move || {
                        if is_dark.get() {
                            "Chế độ hiện tại: Dark Mode (Bấm phím T hoặc Ctrl+T để đổi)"
                        } else {
                            "Chế độ hiện tại: Light Mode (Bấm phím T hoặc Ctrl+T để đổi)"
                        }
                    })
                    .text_size(px(14.0))
                    .text_color(Colors::muted()),
                )
                .child(
                    view()
                        .px(px(16.0))
                        .py(px(10.0))
                        .rounded(px(8.0))
                        .bg(Colors::accent())
                        .items_center()
                        .justify_center()
                        .cursor(Cursor::Pointer)
                        .on_press(toggle_theme)
                        .child(
                            text("Đổi Light / Dark Mode")
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(Colors::on_accent()),
                        ),
                )
        })
}
