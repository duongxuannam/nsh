use nsh_core::{element::desktop::window as app_window, prelude::*};
use nsh_platform_windows as platform;
use scratch_ui::design::Colors;

fn main() -> std::process::ExitCode {
    println!("[lifecycle] 1. Khởi tạo ứng dụng Counter...");
    let option = platform::AppOptions {
        title: "Counter".to_owned(),
        app_id: "dev.scratch.counter".to_owned(),
        size: (520, 300),
        appearance: platform::Appearance::System,
        ..Default::default()
    };
    let code = platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<CounterApp>()),
        option,
    );
    print!("Exit app");
    code
}

fn action_button(label: &'static str, is_primary: bool, on_click: impl Fn() + 'static) -> View {
    let bg = if is_primary {
        Colors::accent()
    } else {
        Colors::surface()
    };
    let fg = if is_primary {
        Colors::on_accent()
    } else {
        Colors::text()
    };
    view()
        .px(px(18.0))
        .py(px(10.0))
        .rounded(px(8.0))
        .bg(bg)
        .border_1()
        .border_color(Colors::border())
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .on_press(on_click)
        .child(
            text(label)
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg),
        )
}

#[component]
pub fn CounterApp() -> impl IntoElement {
    println!("[lifecycle] 2. Mount cây UI CounterApp (chỉ chạy 1 lần)");
    let count = signal(0i32);
    let inc = move || {
        count.update(|n| *n += 1);
        print!("event click + 1")
    };
    let dec = move || {
        count.update(|n| *n -= 1);
        print!("event click -1")
    };

    let reset = move || {
        count.set(0);
        print!("event reset");
    };

    on_key("up", move |_| inc());
    on_key("down", move |_| dec());
    on_key("r", move |_| reset());

    app_window()
        .id("counter")
        .title("Counter App")
        .default_size(size(px(520.0), px(380.0)))
        .content(move || {
            view()
                .flex_1()
                .p(px(24.0))
                .bg(Colors::background())
                .items_center()
                .child(
                    view()
                        .p(px(28.0))
                        .gap(px(20.0))
                        .rounded(px(14.0))
                        .bg(Colors::surface())
                        .border_1()
                        .border_color(Colors::border())
                        .items_center()
                        .child(
                            text("Bo dem")
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(Colors::muted()),
                        )
                        .child(
                            // render moi khi state change
                            text(move || format!("{}", count.get()))
                                .text_size(px(48.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(Colors::text()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .gap(px(10.0))
                                .child(action_button("-1", false, dec))
                                .child(action_button("reset", false, reset))
                                .child(action_button("+1", true, inc)),
                        ),
                )
        })
}
