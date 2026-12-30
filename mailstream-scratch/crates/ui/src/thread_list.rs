use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use nsh_core::prelude::*;
use scratch_ffi::display::ThreadRowViewModel;

use crate::design::Colors;
use crate::thread_row::{ThreadRowEvent, thread_row_view};

/// Bộ đếm để bạn tận mắt thấy: dù mảng có 10.000 thư, NSH chỉ tạo vài chục cell slot!
static ALLOCATED_SLOTS: AtomicUsize = AtomicUsize::new(0);

pub fn allocated_slot_count() -> usize {
    ALLOCATED_SLOTS.load(Ordering::SeqCst)
}

pub fn reset_allocated_slot_count() {
    ALLOCATED_SLOTS.store(0, Ordering::SeqCst);
}

/// Danh sách hội thoại ảo hóa (Virtualized List) chịu tải 10.000+ dòng ở 120 FPS.
pub fn virtual_thread_list(
    rows: Signal<Vec<ThreadRowViewModel>>,
    selected: Signal<Option<(String, String)>>,
    on_event: impl Fn(ThreadRowEvent) + 'static,
) -> View {
    let emit: Rc<dyn Fn(ThreadRowEvent)> = Rc::new(on_event);
    let is_empty = computed(move || rows.with(|r| r.is_empty()));

    view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .rounded(px(12.0))
        .bg(Colors::surface())
        .border_1()
        .border_color(Colors::border())
        .overflow_hidden()
        .child(dynamic(move || {
            if is_empty.get() {
                return Some(
                    view()
                        .flex_1()
                        .items_center()
                        .justify_center()
                        .p(px(24.0))
                        .child(
                            text("Hộp thư trống — không có hội thoại nào.")
                                .text_size(px(13.5))
                                .text_color(Colors::muted()),
                        )
                        .into_element(),
                );
            }

            let emit_for_list = Rc::clone(&emit);

            Some(
                list(
                    // Chỉ đọc độ dài mảng O(1), KHÔNG clone Vec 10.000 phần tử
                    move || rows.with(|r| r.len()),
                    move |at: Position| {
                        ALLOCATED_SLOTS.fetch_add(1, Ordering::SeqCst);
                        let emit_cell = Rc::clone(&emit_for_list);

                        // Chỉ theo dõi đúng 1 phần tử tại `at.index()` của slot này
                        let row_vm = computed(move || {
                            let idx = at.index();
                            rows.with(|list| list.get(idx).cloned())
                        });

                        // Chỉ tính lại `is_selected` cho các dòng liên quan khi đổi thư đang chọn
                        let row_selected = computed(move || {
                            let idx = at.index();
                            selected.with(|sel| {
                                let Some((sel_acc, sel_id)) = sel else {
                                    return false;
                                };
                                rows.with(|list| {
                                    list.get(idx).is_some_and(|vm| {
                                        &vm.account_id == sel_acc && &vm.id == sel_id
                                    })
                                })
                            })
                        });

                        view().pb(px(6.0)).child(dynamic(move || {
                            let vm = row_vm.get()?;
                            let is_sel = row_selected.get();
                            let emit_row = Rc::clone(&emit_cell);
                            Some(
                                thread_row_view(&vm, is_sel, move |ev| emit_row(ev)).into_element(),
                            )
                        }))
                    },
                )
                .key_at(move |i| {
                    rows.with(|r| {
                        r.get(i)
                            .map(|vm| format!("{}:{}", vm.account_id, vm.id))
                            .unwrap_or_default()
                    })
                })
                .estimated_item_size(|| px(80.0))
                .content_padding_x(|| px(10.0))
                .content_padding_y(px(10.0))
                .flex_1()
                .test_id("virtual-thread-list")
                .into_element(),
            )
        }))
}
