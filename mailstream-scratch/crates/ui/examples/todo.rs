use nsh_base::input;
use nsh_core::{element::desktop::window as app_window, keymap::When, prelude::*};
use nsh_platform_windows as platform;
use scratch_ui::design::Colors;

fn main() -> std::process::ExitCode {
    let options = platform::AppOptions {
        title: "Scratch UI · Todo List".to_owned(),
        app_id: "dev.scratch.todo".to_owned(),
        size: (620, 560),
        appearance: platform::Appearance::Light,
        ..Default::default()
    };

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<TodoApp>()),
        options,
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TodoItem {
    id: u64,
    title: String,
    done: bool,
}

fn small_btn(label: &'static str, is_primary: bool, on_click: impl Fn() + 'static) -> View {
    let bg = if is_primary {
        Colors::accent()
    } else {
        Colors::background()
    };
    let fg = if is_primary {
        Colors::on_accent()
    } else {
        Colors::text()
    };

    view()
        .px(px(12.0))
        .py(px(6.0))
        .rounded(px(7.0))
        .bg(bg)
        .border_1()
        .border_color(Colors::border())
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_press(on_click)
        .child(
            text(label)
                .text_size(px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg),
        )
}

#[component]
pub fn TodoApp() -> impl IntoElement {
    let items = signal(vec![
        TodoItem {
            id: 1,
            title: "Đọc kiến trúc Native Shell".to_owned(),
            done: true,
        },
        TodoItem {
            id: 2,
            title: "Thử gõ tiếng Việt có dấu & xóa dòng giữa".to_owned(),
            done: false,
        },
        TodoItem {
            id: 3,
            title: "Kiểm tra phím Esc khi đang nhập".to_owned(),
            done: false,
        },
    ]);
    let next_id = signal(4u64);
    let draft = signal(String::new());

    // Trạng thái sửa trực tiếp theo ID ổn định
    let editing_id = signal::<Option<u64>>(None);
    let edit_draft = signal(String::new());
    // Dòng đang được chọn/focus để kiểm tra khi xóa dòng giữa
    let selected_id = signal::<Option<u64>>(Some(2));

    let add_todo = move || {
        let trimmed = draft.get_untracked().trim().to_owned();
        if trimmed.is_empty() {
            return;
        }
        let id = next_id.get_untracked();
        next_id.set(id + 1);
        items.update(|list| {
            list.push(TodoItem {
                id,
                title: trimmed,
                done: false,
            });
        });
        draft.set(String::new());
        selected_id.set(Some(id));
    };

    // Phím Esc hoạt động NGAY CẢ KHI đang gõ chữ trong ô input (`When::Always`)
    let always_opts = KeyOptions {
        when: When::Always,
        ..Default::default()
    };
    on_key_with("escape", always_opts, move |_| {
        if editing_id.get_untracked().is_some() {
            editing_id.set(None);
            edit_draft.set(String::new());
        } else if !draft.get_untracked().is_empty() {
            draft.set(String::new());
        }
    });

    app_window()
        .id("todo")
        .title("Scratch UI · Todo List")
        .default_size(size(px(620.0), px(560.0)))
        .content(move || {
            view()
                .flex_1()
                .p(px(20.0))
                .gap(px(14.0))
                .bg(Colors::background())
                // Thanh tiêu đề + thêm công việc mới
                .child(
                    view()
                        .p(px(14.0))
                        .gap(px(10.0))
                        .rounded(px(12.0))
                        .bg(Colors::surface())
                        .border_1()
                        .border_color(Colors::border())
                        .child(
                            text("Danh sách việc cần làm (Todo List)")
                                .text_size(px(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(Colors::text()),
                        )
                        .child(
                            view()
                                .flex_row()
                                .gap(px(8.0))
                                .items_center()
                                .child(
                                    input()
                                        .flex_1()
                                        .h(px(36.0))
                                        .px(px(10.0))
                                        .rounded(px(8.0))
                                        .bg(Colors::background())
                                        .border_1()
                                        .border_color(Colors::border())
                                        .text_size(px(13.5))
                                        .text_color(Colors::text())
                                        .placeholder_color(Colors::placeholder_hsla)
                                        .placeholder("Nhập việc mới bằng tiếng Việt... (Enter để thêm, Esc để xóa)")
                                        .value(move || draft.get())
                                        .on_change(move |v: &str| draft.set(v.to_owned()))
                                        .on_submit(move |_: &str| add_todo()),
                                )
                                .child(small_btn("Thêm", true, add_todo)),
                        ),
                )
                // Danh sách cuộn được với ID ổn định (`.key(...)`)
                .child(
                    scroll().flex_1().child(
                        view().gap(px(8.0)).child(dynamic(move || {
                            let current_items = items.get();
                            let active_edit = editing_id.get();
                            let active_sel = selected_id.get();

                            current_items
                                .into_iter()
                                .map(|item| {
                                    let id = item.id;
                                    let is_editing = active_edit == Some(id);
                                    let is_selected = active_sel == Some(id);
                                    let title_for_edit = item.title.clone();

                                    let save_edit = move || {
                                        let new_title = edit_draft.get_untracked().trim().to_owned();
                                        if !new_title.is_empty() {
                                            items.update(|list| {
                                                if let Some(found) = list.iter_mut().find(|t| t.id == id) {
                                                    found.title = new_title;
                                                }
                                            });
                                        }
                                        editing_id.set(None);
                                    };

                                    let delete_row = move || {
                                        items.update(|list| {
                                            if let Some(pos) = list.iter().position(|t| t.id == id) {
                                                list.remove(pos);
                                                // Nếu xóa đúng dòng đang chọn -> chuyển chọn sang dòng kế cận
                                                if selected_id.get_untracked() == Some(id) {
                                                    let next_sel = list
                                                        .get(pos)
                                                        .or_else(|| pos.checked_sub(1).and_then(|p| list.get(p)))
                                                        .map(|t| t.id);
                                                    selected_id.set(next_sel);
                                                }
                                            }
                                        });
                                        if editing_id.get_untracked() == Some(id) {
                                            editing_id.set(None);
                                        }
                                    };

                                    let middle: View = if is_editing {
                                        view()
                                            .flex_1()
                                            .flex_row()
                                            .gap(px(6.0))
                                            .items_center()
                                            .child(
                                                input()
                                                    .flex_1()
                                                    .h(px(30.0))
                                                    .px(px(8.0))
                                                    .rounded(px(6.0))
                                                    .bg(Colors::background())
                                                    .border_1()
                                                    .border_color(Colors::accent())
                                                    .text_size(px(13.5))
                                                    .text_color(Colors::text())
                                                    .value(move || edit_draft.get())
                                                    .on_change(move |v: &str| edit_draft.set(v.to_owned()))
                                                    .on_submit(move |_: &str| save_edit()),
                                            )
                                            .child(small_btn("Lưu", true, save_edit))
                                    } else {
                                        let prefix = if item.done { "[x]" } else { "[ ]" };
                                        view()
                                            .flex_1()
                                            .cursor(Cursor::Pointer)
                                            .on_press(move || {
                                                selected_id.set(Some(id));
                                                items.update(|list| {
                                                    if let Some(found) = list.iter_mut().find(|t| t.id == id) {
                                                        found.done = !found.done;
                                                    }
                                                });
                                            })
                                            .child(
                                                text(format!("{prefix} #{} · {}", item.id, item.title))
                                                    .text_size(px(14.0))
                                                    .text_color(if item.done {
                                                        Colors::muted()
                                                    } else {
                                                        Colors::text()
                                                    }),
                                            )
                                    };

                                    view()
                                        .key(format!("todo-{id}"))
                                        .p(px(12.0))
                                        .rounded(px(10.0))
                                        .bg(Colors::surface())
                                        .border_1()
                                        .border_color(if is_selected {
                                            Colors::accent()
                                        } else {
                                            Colors::border()
                                        })
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(middle)
                                        .child(small_btn("Sửa", false, move || {
                                            selected_id.set(Some(id));
                                            edit_draft.set(title_for_edit.clone());
                                            editing_id.set(Some(id));
                                        }))
                                        .child(small_btn("Xóa", false, delete_row))
                                        .into_element()
                                })
                                .collect::<Vec<AnyElement>>()
                        })),
                    ),
                )
        })
}
