use crate::model::Message;

pub trait MailSource {
    fn fetch_messages(&self) -> Result<Vec<Message>, String>;
}

pub struct OkSource(pub Vec<Message>);
impl MailSource for OkSource {
    fn fetch_messages(&self) -> Result<Vec<Message>, String> {
        Ok(self.0.clone())
    }
}

pub struct ErrSource(pub String);
impl MailSource for ErrSource {
    fn fetch_messages(&self) -> Result<Vec<Message>, String> {
        Err(self.0.clone())
    }
}

pub fn count_unread_from(source: &dyn MailSource) -> Result<usize, String> {
    let msgs = source.fetch_messages()?;
    Ok(msgs.iter().filter(|m| m.is_unread).count())
}

#[cfg(test)]
mod tests {
    use crate::model::Mailbox;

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
    fn test_mail_source_trait() {
        let ok_src = OkSource(vec![sample_message()]);
        let err_src = ErrSource("Failed to fetch messages".to_string());

        assert_eq!(count_unread_from(&ok_src), Ok(1));
        assert_eq!(
            count_unread_from(&err_src),
            Err("Failed to fetch messages".to_string())
        );
    }
}
