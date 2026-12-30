use chrono::{Datelike, Local, TimeZone};
use scratch_engine::model::{Address, MessageEnvelope};

/// Bảng 8 màu nền Avatar dịu mắt (định dạng `0xAARRGGBB`).
const AVATAR_PALETTE: [u32; 8] = [
    0xFF2E6F95, 0xFF7A4E9D, 0xFF2F7D5C, 0xFFB85D3B, 0xFF8C4A6E, 0xFF3F6A8A, 0xFF6B705C, 0xFFA25B5B,
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvatarBadge {
    pub initials: String,
    pub color_argb: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubjectParts {
    /// Nhãn trong ngoặc vuông đầu tiêu đề nếu có, ví dụ `"[Rust]"` -> `"Rust"`.
    pub tag: Option<String>,
    /// Tiêu đề đã gọt bỏ `Re:` / `Fwd:` lặp lại, hoặc `"(No subject)"`.
    pub title: String,
}

/// Dữ liệu 1 dòng thư đã tính sẵn hoàn chỉnh để UI chỉ việc vẽ 120 FPS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadRowViewModel {
    pub account_id: String,
    pub id: String,
    pub thread_id: String,
    pub sender_label: String,
    pub avatar: AvatarBadge,
    pub subject_tag: Option<String>,
    pub subject_title: String,
    pub snippet: String,
    pub when_label: String,
    pub message_count: usize,
    pub has_attachments: bool,
    pub is_unread: bool,
    pub is_starred: bool,
    pub snoozed_until: Option<String>,
}

/// Tính 1–2 chữ cái đầu (an toàn với tiếng Việt UTF-8) + màu cố định theo email.
pub fn avatar_for(addr: &Address) -> AvatarBadge {
    let source = addr
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&addr.email);

    let mut words = source
        .split(|c: char| c.is_whitespace() || c == '@' || c == '.' || c == '_' || c == '-')
        .filter(|w| !w.is_empty());

    let first = words.next().and_then(|w| w.chars().next());
    let second = words.next().and_then(|w| w.chars().next());

    let initials: String = match (first, second) {
        (Some(a), Some(b)) => format!("{a}{b}").to_uppercase(),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".to_owned(),
    };

    // Băm nhẹ email để cùng 1 người luôn ra cùng 1 màu
    let hash = addr.email.trim().bytes().fold(5381u32, |acc, b| {
        acc.wrapping_mul(33)
            .wrapping_add(b.to_ascii_lowercase() as u32)
    });
    let color_argb = AVATAR_PALETTE[(hash as usize) % AVATAR_PALETTE.len()];

    AvatarBadge {
        initials,
        color_argb,
    }
}

/// Format ngày giờ kiểu hộp thư:
/// - Cùng ngày hôm nay -> `"10:42 AM"`
/// - Hôm qua -> `"Yesterday"`
/// - Cùng năm -> `"Dec 12"`
/// - Năm cũ -> `"12/05/2025"`
pub fn format_list_date(ts: i64, now_ts: i64) -> String {
    let Some(dt) = Local.timestamp_opt(ts, 0).single() else {
        return String::new();
    };
    let Some(now) = Local.timestamp_opt(now_ts, 0).single() else {
        return dt.format("%m/%d/%Y").to_string();
    };

    let dt_day = dt.date_naive();
    let today = now.date_naive();

    if dt_day == today {
        // Loại bỏ số 0 đứng đầu giờ (ví dụ "09:15 AM" -> "9:15 AM")
        let s = dt.format("%I:%M %p").to_string();
        s.strip_prefix('0').unwrap_or(&s).to_owned()
    } else if today.pred_opt() == Some(dt_day) {
        "Yesterday".to_owned()
    } else if dt_day.year() == today.year() {
        dt.format("%b %-d").to_string()
    } else {
        dt.format("%m/%d/%Y").to_string()
    }
}

/// Gọt bỏ `Re:` / `Fwd:` lặp lại và tách `[Tag]` ở đầu tiêu đề.
pub fn parse_subject(raw: Option<&str>) -> SubjectParts {
    let mut s = raw.unwrap_or("").trim();

    // Lặp gọt bỏ Re:, Fwd:, FW: (không phân biệt hoa/thường)
    loop {
        let lower = s.to_ascii_lowercase();
        if let Some(rest) = lower
            .strip_prefix("re:")
            .or_else(|| lower.strip_prefix("fwd:"))
            .or_else(|| lower.strip_prefix("fw:"))
        {
            let cut = s.len() - rest.len();
            s = s[cut..].trim_start();
        } else {
            break;
        }
    }

    // Tách [Tag] ở đầu nếu có
    let mut tag = None;
    if let Some(after_open) = s.strip_prefix('[')
        && let Some(close_idx) = after_open.find(']')
    {
        let inner = after_open[..close_idx].trim();
        if !inner.is_empty() {
            tag = Some(inner.to_owned());
            s = after_open[close_idx + 1..].trim_start();
        }
    }

    let title = if s.is_empty() {
        "(No subject)".to_owned()
    } else {
        s.to_owned()
    };

    SubjectParts { tag, title }
}

/// Chuyển 1 `MessageEnvelope` thành `ThreadRowViewModel` sẵn sàng render.
pub fn to_thread_row_vm(
    env: &MessageEnvelope,
    message_count: usize,
    has_attachments: bool,
    now_ts: i64,
) -> ThreadRowViewModel {
    let sender_label = env
        .from
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&env.from.email)
        .to_owned();
    let subj = parse_subject(env.subject.as_deref());

    ThreadRowViewModel {
        account_id: env.account_id.clone(),
        id: env.id.clone(),
        thread_id: env.thread_id.clone(),
        sender_label,
        avatar: avatar_for(&env.from),
        subject_tag: subj.tag,
        subject_title: subj.title,
        snippet: env.snippet.trim().to_owned(),
        when_label: format_list_date(env.date, now_ts),
        message_count: message_count.max(1),
        has_attachments,
        is_unread: env.is_unread,
        is_starred: env.is_starred,
        snoozed_until: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_list_date_today_yesterday_older() {
        // Cố định một mốc giữa trưa (14:30 ngày 2026-12-24 theo giờ máy)
        let now = Local
            .with_ymd_and_hms(2026, 12, 24, 14, 30, 0)
            .unwrap()
            .timestamp();
        let morning = Local
            .with_ymd_and_hms(2026, 12, 24, 9, 5, 0)
            .unwrap()
            .timestamp();
        let yesterday = Local
            .with_ymd_and_hms(2026, 12, 23, 18, 0, 0)
            .unwrap()
            .timestamp();
        let earlier_this_year = Local
            .with_ymd_and_hms(2026, 11, 7, 10, 0, 0)
            .unwrap()
            .timestamp();
        let last_year = Local
            .with_ymd_and_hms(2025, 5, 12, 10, 0, 0)
            .unwrap()
            .timestamp();

        assert_eq!(format_list_date(morning, now), "9:05 AM");
        assert_eq!(format_list_date(yesterday, now), "Yesterday");
        assert_eq!(format_list_date(earlier_this_year, now), "Nov 7");
        assert_eq!(format_list_date(last_year, now), "05/12/2025");
    }

    #[test]
    fn test_parse_subject_and_avatar_vietnamese() {
        let parts = parse_subject(Some("Re: Fwd: [Billing] Hóa đơn tháng 12"));
        assert_eq!(parts.tag.as_deref(), Some("Billing"));
        assert_eq!(parts.title, "Hóa đơn tháng 12");

        let empty = parse_subject(Some("Re:   "));
        assert_eq!(empty.title, "(No subject)");

        let av = avatar_for(&Address {
            name: Some("Đặng Xuân Nam".to_owned()),
            email: "nam@example.com".to_owned(),
        });
        assert_eq!(av.initials, "ĐX");
    }
}
