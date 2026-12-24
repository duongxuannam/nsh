use nsh_platform_windows as platform;
use scratch_ui::mini_chat::MiniChatApp;

fn main() -> std::process::ExitCode {
    let options = platform::AppOptions {
        title: "Scratch UI · Mini Chat".to_owned(),
        app_id: "dev.scratch.minichat".to_owned(),
        size: (880, 560),
        appearance: platform::Appearance::Light,
        ..Default::default()
    };

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<MiniChatApp>()),
        options,
    )
}
