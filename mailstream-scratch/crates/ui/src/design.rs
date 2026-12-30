use nsh_core::prelude::*;

/// Chuyển mã màu `0xAARRGGBB` sang `Rgba` (`0xRRGGBBAA`) của NSH.
pub const fn argb(value: u32) -> Rgba {
    rgba(value.rotate_left(8))
}

/// Tạo màu tự động đổi theo chế độ Light / Dark mà không cần viết lại cây UI.
pub fn adaptive(light: u32, dark: u32) -> AdaptiveColor {
    AdaptiveColor::new(argb(light), argb(dark))
}

pub struct Colors;

impl Colors {
    /// Nền cửa sổ chính
    pub fn background() -> AdaptiveColor {
        adaptive(0xFFF8F3EC, 0xFF16120F)
    }
    /// Nền thẻ / khung nổi (card, reading pane, modal)
    pub fn surface() -> AdaptiveColor {
        adaptive(0xFFFFFDF9, 0xFF231E1B)
    }
    /// Đường viền thẻ / khung
    pub fn border() -> AdaptiveColor {
        adaptive(0xFFD8CEC3, 0xFF3B342E)
    }
    /// Chữ chính
    pub fn text() -> AdaptiveColor {
        adaptive(0xFF2B2420, 0xFFF6EFE7)
    }
    /// Chữ phụ (mô tả, thời gian, gợi ý phím tắt)
    pub fn muted() -> AdaptiveColor {
        adaptive(0xFF7A6F67, 0xFFA59B92)
    }
    /// Màu nhấn (nút chính, mục đang chọn)
    pub fn accent() -> AdaptiveColor {
        adaptive(0xFF0066CC, 0xFF4DA3FF)
    }
    /// Chữ nằm trên nền `accent`
    pub fn on_accent() -> AdaptiveColor {
        adaptive(0xFFFFFFFF, 0xFF101418)
    }

    /// Màu chữ mờ cho placeholder của ô `nsh_base::input()`
    pub fn placeholder_hsla() -> Hsla {
        if dark() {
            argb(0x59F6EFE7).into()
        } else {
            argb(0x592B2420).into()
        }
    }

    /// Lớp phủ nhẹ khi rê chuột (hover)
    pub fn hover() -> AdaptiveColor {
        adaptive(0x126B4524, 0x1AFFE8D0)
    }
    /// Lớp phủ khi nhấn giữ chuột (active/pressed)
    pub fn pressed() -> AdaptiveColor {
        adaptive(0x226B4524, 0x2EFFE8D0)
    }
    /// Màu vàng cho ngôi sao đánh dấu thư
    pub fn star() -> AdaptiveColor {
        adaptive(0xFFF5A623, 0xFFFFB800)
    }
}
