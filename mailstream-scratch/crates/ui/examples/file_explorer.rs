use nsh_core::{element::desktop::window as app_window, prelude::*};
use nsh_platform_windows as platform;
use scratch_ui::design::Colors;
use std::time::Duration;

const DEFAULT_SIDEBAR_W: f32 = 220.0;
const MIN_SIDEBAR_W: f32 = 140.0;
const MAX_SIDEBAR_W: f32 = 380.0;

fn main() -> std::process::ExitCode {
    let options = platform::AppOptions {
        title: "Scratch UI · File Explorer".to_owned(),
        app_id: "dev.scratch.explorer".to_owned(),
        size: (860, 560),
        appearance: platform::Appearance::Light,
        ..Default::default()
    };

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<FileExplorerApp>()),
        options,
    )
}

fn fake_files_for(folder: &str) -> Vec<(String, String)> {
    (1..=28)
        .map(|i| {
            let ext = match folder {
                "Pictures" => "png",
                "Projects" => "rs",
                "Downloads" => "zip",
                _ => "md",
            };
            (
                format!("{folder}_item_{i:02}.{ext}"),
                format!("{} KB", i * 18 + 4),
            )
        })
        .collect()
}

#[component]
pub fn FileExplorerApp() -> impl IntoElement {
    let folders = ["Documents", "Downloads", "Pictures", "Projects"];
    let active_folder = signal("Projects".to_owned());
    let selected_file = signal::<Option<String>>(None);

    // Chiều rộng người dùng chọn (nhớ lại để khi mở lại Sidebar về đúng độ rộng cũ)
    let user_width = signal(DEFAULT_SIDEBAR_W);
    // Chiều rộng thực tế đang vẽ trên màn hình (chạy từ 0.0 <-> user_width)
    let current_w = signal(DEFAULT_SIDEBAR_W);
    let sidebar_open = signal(true);

    // Bộ đếm thế hệ để hủy animation cũ ngay khi người dùng bấm đảo chiều giữa chừng
    let anim_epoch = signal(0u64);
    // Trạng thái kéo vách ngăn: (chiều_rộng_lúc_bắt_đầu_kéo, tọa_độ_x_lúc_bắt_đầu)
    let drag_start = signal::<Option<(f32, f32)>>(None);

    let toggle_sidebar = move || {
        let next_open = !sidebar_open.get_untracked();
        sidebar_open.set(next_open);

        let my_epoch = anim_epoch.get_untracked().wrapping_add(1);
        anim_epoch.set(my_epoch);

        let from_w = current_w.get_untracked();
        let to_w = if next_open {
            user_width.get_untracked()
        } else {
            0.0
        };

        // Chạy 14 bước (~200ms) với hàm ease-out cubic mượt mà
        spawn(async move {
            let steps = 14u32;
            for step in 1..=steps {
                timer(Duration::from_millis(14)).await;
                // Nếu người dùng vừa bấm đảo chiều hoặc kéo tay -> dừng ngay task cũ!
                if anim_epoch.get_untracked() != my_epoch {
                    return;
                }
                let t = step as f32 / steps as f32;
                let eased = 1.0 - (1.0 - t).powi(3);
                let w = if step == steps {
                    to_w // Bước cuối chốt cứng để không lệch dù chỉ 0.01px
                } else {
                    from_w + (to_w - from_w) * eased
                };
                current_w.set(w);
            }
        });
    };

    on_key("mod+b", move |_| toggle_sidebar());

    app_window()
        .id("explorer")
        .title("Scratch UI · File Explorer")
        .default_size(size(px(860.0), px(560.0)))
        .content(move || {
            view()
                .flex_1()
                .p(px(14.0))
                .gap(px(10.0))
                .bg(Colors::background())
                // Thanh công cụ trên cùng: nút đóng mở Sidebar + đo chiều rộng thực tế + file đang chọn
                .child(
                    view()
                        .h(px(44.0))
                        .px(px(14.0))
                        .rounded(px(10.0))
                        .bg(Colors::surface())
                        .border_1()
                        .border_color(Colors::border())
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(12.0))
                                .child(
                                    view()
                                        .px(px(12.0))
                                        .py(px(6.0))
                                        .rounded(px(7.0))
                                        .bg(Colors::accent())
                                        .cursor(Cursor::Pointer)
                                        .on_press(toggle_sidebar)
                                        .child(
                                            text("Đóng / Mở Sidebar (Ctrl+B)")
                                                .text_size(px(12.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(Colors::on_accent()),
                                        ),
                                )
                                .child(
                                    text(move || {
                                        format!("Sidebar width: {:.1} px", current_w.get())
                                    })
                                    .text_size(px(12.5))
                                    .text_color(Colors::muted()),
                                ),
                        )
                        .child(
                            text(move || match selected_file.get() {
                                Some(name) => format!("Đang chọn: {name}"),
                                None => "Chưa chọn file nào".to_owned(),
                            })
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(Colors::text()),
                        ),
                )
                // Khu vực chính: Sidebar + Splitter + Danh sách File
                .child(
                    view()
                        .flex_1()
                        .min_h(px(0.0))
                        .flex_row()
                        // 1. CỘT TRÁI: SIDEBAR (có overflow_hidden để clip sạch khi đóng về 0px)
                        .child(
                            view()
                                .w(move || px(current_w.get()))
                                .flex_shrink_0()
                                .overflow_hidden()
                                .rounded(px(12.0))
                                .bg(Colors::surface())
                                .border_1()
                                .border_color(Colors::border())
                                .child(
                                    view()
                                        .w(px(MAX_SIDEBAR_W))
                                        .p(px(10.0))
                                        .gap(px(4.0))
                                        .child(
                                            text("THƯ MỤC")
                                                .px(px(8.0))
                                                .py(px(6.0))
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(Colors::muted()),
                                        )
                                        .child(folders.into_iter().map(|name| {
                                            let folder_str = name.to_owned();
                                            let folder_check = folder_str.clone();
                                            view()
                                                .px(px(10.0))
                                                .py(px(8.0))
                                                .rounded(px(8.0))
                                                .cursor(Cursor::Pointer)
                                                .bg(move || {
                                                    if active_folder.get() == folder_check {
                                                        Colors::accent()
                                                    } else {
                                                        AdaptiveColor::TRANSPARENT
                                                    }
                                                })
                                                .on_press(move || {
                                                    active_folder.set(folder_str.clone());
                                                    selected_file.set(None);
                                                })
                                                .child(
                                                    text(name)
                                                        .text_size(px(13.5))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(move || {
                                                            if active_folder.get() == name {
                                                                Colors::on_accent()
                                                            } else {
                                                                Colors::text()
                                                            }
                                                        }),
                                                )
                                        })),
                                ),
                        )
                        // 2. VÁCH NGĂN KÉO ĐƯỢC (SPLITTER — nhấp đúp để reset về 220px)
                        .child(
                            view()
                                .w(px(10.0))
                                .flex_shrink_0()
                                .items_center()
                                .justify_center()
                                .cursor(Cursor::ColResize)
                                .on_press(move |e: &PressEvent| {
                                    if e.clicks >= 2 && sidebar_open.get_untracked() {
                                        anim_epoch.update(|g| *g = g.wrapping_add(1));
                                        user_width.set(DEFAULT_SIDEBAR_W);
                                        current_w.set(DEFAULT_SIDEBAR_W);
                                    }
                                })
                                .claim_touches(TouchClaim::on_start())
                                .on_responder_grant(move |e: &ResponderEvent| {
                                    if !sidebar_open.get_untracked() {
                                        return;
                                    }
                                    anim_epoch.update(|g| *g = g.wrapping_add(1));
                                    drag_start.set(Some((current_w.get_untracked(), e.page.x.0)));
                                })
                                .on_responder_move(move |e: &ResponderEvent| {
                                    let Some((start_w, start_x)) = drag_start.get_untracked()
                                    else {
                                        return;
                                    };
                                    let next_w = (start_w + (e.page.x.0 - start_x))
                                        .clamp(MIN_SIDEBAR_W, MAX_SIDEBAR_W);
                                    user_width.set(next_w);
                                    current_w.set(next_w);
                                })
                                .on_responder_release(move |_: &ResponderEvent| {
                                    drag_start.set(None);
                                }),
                        )
                        // 3. CỘT PHẢI: DANH SÁCH FILE CUỘN & CLIPPING
                        .child(
                            view()
                                .flex_1()
                                .min_w(px(0.0))
                                .min_h(px(0.0))
                                .rounded(px(12.0))
                                .bg(Colors::surface())
                                .border_1()
                                .border_color(Colors::border())
                                .overflow_hidden()
                                .child(scroll().flex_1().child(
                                    view().p(px(10.0)).gap(px(6.0)).child(dynamic(move || {
                                        let folder = active_folder.get();
                                        let cur_sel = selected_file.get();

                                        fake_files_for(&folder)
                                            .into_iter()
                                            .map(|(fname, fsize)| {
                                                let is_sel =
                                                    cur_sel.as_deref() == Some(fname.as_str());
                                                let fname_click = fname.clone();

                                                view()
                                                    .key(fname.clone())
                                                    .h(px(40.0))
                                                    .px(px(12.0))
                                                    .rounded(px(8.0))
                                                    .border_1()
                                                    .border_color(if is_sel {
                                                        Colors::accent()
                                                    } else {
                                                        Colors::border()
                                                    })
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .cursor(Cursor::Pointer)
                                                    .on_press(move || {
                                                        selected_file
                                                            .set(Some(fname_click.clone()));
                                                    })
                                                    .child(
                                                        text(fname)
                                                            .text_size(px(13.5))
                                                            .text_color(Colors::text()),
                                                    )
                                                    .child(
                                                        text(fsize)
                                                            .text_size(px(12.0))
                                                            .text_color(Colors::muted()),
                                                    )
                                                    .into_element()
                                            })
                                            .collect::<Vec<AnyElement>>()
                                    })),
                                )),
                        ),
                )
        })
}
