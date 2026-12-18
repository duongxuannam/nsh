use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Hash, Eq)]
pub enum Mailbox {
    Inbox,
    Archive,
    Trash,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum MailAction {
    MarkRead,
    MarkUnread,
    MoveTo(Mailbox),
    ToggleStar,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub subject: Option<String>,
    pub mailbox: Mailbox,
    pub is_unread: bool,
    pub is_starred: bool,
    #[serde(default)]
    pub sent_at: i64,
}

pub fn read_subject(msg: &Message) -> &str {
    msg.subject
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("No subject")
}

pub fn parse_message(json: &str) -> Result<Message, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn preview_body(body: &str, max_chars: usize) -> &str {
    let trimmed = body.trim();
    match trimmed.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => &trimmed[..byte_idx],
        None => trimmed,
    }
}

pub fn unread_sorted(message: &[Message]) -> Vec<&Message> {
    let mut list: Vec<&Message> = message.iter().filter(|m| m.is_unread).collect();

    list.sort_by(|a, b| b.sent_at.cmp(&a.sent_at).then_with(|| a.id.cmp(&b.id)));
    list
}

pub fn group_by_mailbox(messages: &[Message]) -> HashMap<Mailbox, Vec<&Message>> {
    let mut groups: HashMap<Mailbox, Vec<&Message>> = HashMap::new();
    for msg in messages {
        groups.entry(msg.mailbox.clone()).or_default().push(msg);
    }
    groups
}

pub fn apply_action(msg: &mut Message, action: MailAction) {
    match action {
        MailAction::MarkRead => msg.is_unread = false,
        MailAction::MarkUnread => msg.is_unread = true,
        MailAction::MoveTo(mailbox) => msg.mailbox = mailbox,
        MailAction::ToggleStar => msg.is_starred = !msg.is_starred,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_message() -> Message {
        Message {
            id: "1".to_string(),
            subject: Some("Hello".to_string()),
            mailbox: Mailbox::Inbox,
            is_unread: true,
            is_starred: false,
            sent_at: 0,
        }
    }

    #[test]
    fn test_borrow_and_actions() {
        let mut msg = sample_message();
        let sub = read_subject(&msg);
        assert_eq!(sub, "Hello");

        apply_action(&mut msg, MailAction::MarkRead);
        assert!(!msg.is_unread);

        apply_action(&mut msg, MailAction::ToggleStar);
        assert!(msg.is_starred);

        apply_action(&mut msg, MailAction::MoveTo(Mailbox::Archive));
        assert_eq!(msg.mailbox, Mailbox::Archive);
    }

    #[test]
    fn test_option_subject_and_json_result() {
        let valid_no_subject = r#"{
            "id": "2",
            "mailbox": "Inbox",
            "is_unread": true,
            "is_starred": false
        }"#;
        let msg = parse_message(valid_no_subject).expect("should parse");
        assert_eq!(read_subject(&msg), "No subject");
        assert_eq!(msg.subject, None);

        let missing_field = r#"{
            "id": "m-2",
            "subject": "Thiếu mailbox",
            "is_unread": false,
            "is_starred": false
        }"#;
        assert!(parse_message(missing_field).is_err());
    }

    #[test]
    fn test_body_preview_body_utf8_and_emoji() {
        let body = "  Xin chào 👋🎉 cảm ơn bạn rất nhiều  ";
        // Đếm đúng 11 ký tự: "Xin chào 👋🎉" (không panic dù emoji 4 bytes)
        assert_eq!(preview_body(body, 11), "Xin chào 👋🎉");

        // Chuỗi ngắn hơn max_chars -> giữ nguyên phần đã trim
        assert_eq!(preview_body("Ngắn", 50), "Ngắn");
    }

    #[test]
    fn test_toggle_star_and_custom_mailbox() {
        let mut msg = sample_message();
        apply_action(&mut msg, MailAction::ToggleStar);
        assert!(msg.is_starred);

        apply_action(&mut msg, MailAction::ToggleStar);
        assert!(!msg.is_starred);

        apply_action(
            &mut msg,
            MailAction::MoveTo(Mailbox::Custom("Star".to_string())),
        );
        assert_eq!(msg.mailbox, Mailbox::Custom("Star".to_string()));
    }

    #[test]
    fn test_sort_1000_and_group_by_mailbox() {
        let mut messages = Vec::new();
        for i in 0..1000 {
            messages.push(Message {
                id: i.to_string(),
                subject: Some(format!("Subject {}", i)),
                mailbox: if i % 2 == 0 {
                    Mailbox::Inbox
                } else {
                    Mailbox::Archive
                },
                is_unread: i % 3 == 0,
                is_starred: i % 4 == 0,
                sent_at: i as i64,
            });
        }
        let sorted = unread_sorted(&messages);
        assert_eq!(sorted.len(), 334);
        let groups = group_by_mailbox(&messages);
        assert_eq!(groups.len(), 2);
    }
}
