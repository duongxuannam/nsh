use nsh_core::{element::desktop::window as app_window, prelude::*};
use nsh_platform_windows as platform;
use scratch_ui::design::Colors;

fn main() -> std::process::ExitCode {
    let options = platform::AppOptions {
        title: "Scratch UI · Calculator".to_owned(),
        app_id: "dev.scratch.calculator".to_owned(),
        size: (380, 520),
        appearance: platform::Appearance::Light,
        ..Default::default()
    };

    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<CalculatorApp>()),
        options,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl Op {
    fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "×",
            Self::Div => "÷",
        }
    }
}

#[derive(Clone, PartialEq)]
struct CalcState {
    display: String,
    acc: Option<f64>,
    pending_op: Option<Op>,
    reset_on_next_digit: bool,
    has_error: bool,
}

impl Default for CalcState {
    fn default() -> Self {
        Self {
            display: "0".to_owned(),
            acc: None,
            pending_op: None,
            reset_on_next_digit: false,
            has_error: false,
        }
    }
}

impl CalcState {
    fn clear(&mut self) {
        *self = Self::default();
    }

    fn push_digit(&mut self, ch: char) {
        if self.has_error || self.reset_on_next_digit {
            self.display.clear();
            self.reset_on_next_digit = false;
            self.has_error = false;
        }

        if ch == '.' {
            if self.display.is_empty() {
                self.display.push_str("0.");
            } else if !self.display.contains('.') {
                self.display.push('.');
            }
            return;
        }

        if self.display == "0" {
            self.display.clear();
        }
        if self.display.len() < 16 {
            self.display.push(ch);
        }
    }

    fn backspace(&mut self) {
        if self.has_error || self.reset_on_next_digit {
            self.clear();
            return;
        }
        self.display.pop();
        if self.display.is_empty() || self.display == "-" {
            self.display = "0".to_owned();
        }
    }

    fn set_op(&mut self, op: Op) {
        if self.has_error {
            return;
        }
        self.evaluate();
        if !self.has_error {
            self.acc = self.display.parse::<f64>().ok();
            self.pending_op = Some(op);
            self.reset_on_next_digit = true;
        }
    }

    fn evaluate(&mut self) {
        let (Some(lhs), Some(op)) = (self.acc, self.pending_op) else {
            return;
        };
        let rhs = self.display.parse::<f64>().unwrap_or(0.0);
        self.pending_op = None;
        self.acc = None;
        self.reset_on_next_digit = true;

        if op == Op::Div && rhs == 0.0 {
            self.display = "Error: ÷ 0".to_owned();
            self.has_error = true;
            return;
        }

        let res = match op {
            Op::Add => lhs + rhs,
            Op::Sub => lhs - rhs,
            Op::Mul => lhs * rhs,
            Op::Div => lhs / rhs,
        };
        // Làm gọn số nguyên (ví dụ 12.0 -> "12")
        self.display = if res.fract() == 0.0 && res.abs() < 1e15 {
            format!("{}", res as i64)
        } else {
            format!("{res:.6}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned()
        };
    }

    fn expression_hint(&self) -> String {
        match (self.acc, self.pending_op) {
            (Some(lhs), Some(op)) => format!("{lhs} {}", op.symbol()),
            _ => String::new(),
        }
    }
}

fn calc_key(label: &'static str, is_accent: bool, on_click: impl Fn() + 'static) -> View {
    let focused = signal(false);
    let bg = if is_accent {
        Colors::accent()
    } else {
        Colors::surface()
    };
    let fg = if is_accent {
        Colors::on_accent()
    } else {
        Colors::text()
    };

    view()
        .flex_1()
        .h(px(52.0))
        .rounded(px(10.0))
        .bg(bg)
        .border_1()
        // Viền sáng lên màu accent khi nút đang nhận focus qua phím Tab
        .border_color(move || {
            if focused.get() {
                Colors::accent()
            } else {
                Colors::border()
            }
        })
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .focusable(true)
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press(on_click)
        .child(
            text(label)
                .text_size(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(fg),
        )
}

#[component]
pub fn CalculatorApp() -> impl IntoElement {
    let state = signal(CalcState::default());

    // Đăng ký phím số 0..9
    for d in ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'] {
        let key_name: &'static str = Box::leak(d.to_string().into_boxed_str());
        on_key(key_name, move |_| state.update(|s| s.push_digit(d)));
    }
    on_key(".", move |_| state.update(|s| s.push_digit('.')));
    on_key("shift+=", move |_| state.update(|s| s.set_op(Op::Add)));
    on_key("-", move |_| state.update(|s| s.set_op(Op::Sub)));
    on_key("shift+8", move |_| state.update(|s| s.set_op(Op::Mul)));
    on_key("/", move |_| state.update(|s| s.set_op(Op::Div)));
    on_key("enter", move |_| state.update(|s| s.evaluate()));
    on_key("=", move |_| state.update(|s| s.evaluate()));
    on_key("backspace", move |_| state.update(|s| s.backspace()));
    on_key("escape", move |_| state.update(|s| s.clear()));
    on_key("c", move |_| state.update(|s| s.clear()));

    app_window()
        .id("calculator")
        .title("Scratch UI · Calculator")
        .default_size(size(px(380.0), px(520.0)))
        .attributes({
            let mut attrs = nsh_core::desktop::WindowAttributes::default();
            attrs.min_size = Some(Some(size(px(320.0), px(460.0))));
            attrs
        })
        .content(move || {
            view()
                .flex_1()
                .p(px(16.0))
                .gap(px(12.0))
                .bg(Colors::background())
                // Màn hình hiển thị căn phải
                .child(
                    view()
                        .p(px(16.0))
                        .gap(px(4.0))
                        .rounded(px(12.0))
                        .bg(Colors::surface())
                        .border_1()
                        .border_color(Colors::border())
                        .items_end()
                        .child(
                            text(move || state.get().expression_hint())
                                .text_size(px(13.0))
                                .text_color(Colors::muted())
                                .text_right(),
                        )
                        .child(
                            text(move || state.get().display)
                                .text_size(px(32.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(Colors::text())
                                .text_right(),
                        ),
                )
                // Hàng 1: C, ⌫, ÷
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(calc_key("C", false, move || state.update(|s| s.clear())))
                        .child(calc_key("⌫", false, move || {
                            state.update(|s| s.backspace())
                        }))
                        .child(calc_key("÷", true, move || {
                            state.update(|s| s.set_op(Op::Div))
                        })),
                )
                // Hàng 2: 7 8 9 ×
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(calc_key("7", false, move || {
                            state.update(|s| s.push_digit('7'))
                        }))
                        .child(calc_key("8", false, move || {
                            state.update(|s| s.push_digit('8'))
                        }))
                        .child(calc_key("9", false, move || {
                            state.update(|s| s.push_digit('9'))
                        }))
                        .child(calc_key("×", true, move || {
                            state.update(|s| s.set_op(Op::Mul))
                        })),
                )
                // Hàng 3: 4 5 6 -
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(calc_key("4", false, move || {
                            state.update(|s| s.push_digit('4'))
                        }))
                        .child(calc_key("5", false, move || {
                            state.update(|s| s.push_digit('5'))
                        }))
                        .child(calc_key("6", false, move || {
                            state.update(|s| s.push_digit('6'))
                        }))
                        .child(calc_key("-", true, move || {
                            state.update(|s| s.set_op(Op::Sub))
                        })),
                )
                // Hàng 4: 1 2 3 +
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(calc_key("1", false, move || {
                            state.update(|s| s.push_digit('1'))
                        }))
                        .child(calc_key("2", false, move || {
                            state.update(|s| s.push_digit('2'))
                        }))
                        .child(calc_key("3", false, move || {
                            state.update(|s| s.push_digit('3'))
                        }))
                        .child(calc_key("+", true, move || {
                            state.update(|s| s.set_op(Op::Add))
                        })),
                )
                // Hàng 5: 0 . =
                .child(
                    view()
                        .flex_row()
                        .gap(px(8.0))
                        .child(calc_key("0", false, move || {
                            state.update(|s| s.push_digit('0'))
                        }))
                        .child(calc_key(".", false, move || {
                            state.update(|s| s.push_digit('.'))
                        }))
                        .child(calc_key("=", true, move || state.update(|s| s.evaluate()))),
                )
        })
}
