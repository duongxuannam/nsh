use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Gmail,
    Graph,
    Imap,
    Seed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub email: String,
    pub provider: Provider,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    pub name: Option<String>,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub filename: String,
    pub mime_type: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageEnvelope {
    pub account_id: String,
    pub id: String,
    pub thread_id: String,
    pub from: Address,
    #[serde(default)]
    pub to: Vec<Address>,
    #[serde(default)]
    pub cc: Vec<Address>,
    pub subject: Option<String>,
    pub snippet: String,
    pub date: i64,
    pub is_unread: bool,
    pub is_starred: bool,
    #[serde(default)]
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageBody {
    pub text_plain: Option<String>,
    pub text_html: Option<String>,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreadSummary {
    pub account_id: String,
    pub thread_id: String,
    pub subject: Option<String>,
    #[serde(default)]
    pub participants: Vec<Address>,
    pub message_count: usize,
    pub last_date: i64,
    pub unread_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_json_roundtrip() {
        let acc = Account {
            id: "acc-1".to_string(),
            email: "nam@gmail.com".to_string(),
            provider: Provider::Gmail,
            display_name: Some("Nam".to_string()),
        };
        let acc_json = serde_json::to_string(&acc).unwrap();
        let acc_back: Account = serde_json::from_str(&acc_json).unwrap();
        assert_eq!(acc, acc_back);

        let raw_env = r#"{
            "account_id": "acc-1",
            "id": "msg-1",
            "thread_id": "thr-1",
            "from": { "name": "Alice", "email": "alice@example.com" },
            "subject": "Chào buổi sáng",
            "snippet": "Hôm nay họp lúc 9h...",
            "date": 1734500000,
            "is_unread": true,
            "is_starred": false
        }"#;
        let env: MessageEnvelope = serde_json::from_str(raw_env).unwrap();
        assert_eq!(env.account_id, "acc-1");
        assert!(env.to.is_empty());
        assert!(env.labels.is_empty());

        let body = MessageBody {
            text_plain: Some("Nội dung".to_string()),
            text_html: Some("<p>hehe</p>".to_string()),
            attachments: vec![Attachment {
                id: "att-1".to_string(),
                filename: "invoice.pdf".to_string(),
                mime_type: "application/pdf".to_string(),
                size_bytes: 1024,
            }],
        };
        let body_json = serde_json::to_string(&body).unwrap();
        let body_back: MessageBody = serde_json::from_str(&body_json).unwrap();
        assert_eq!(body, body_back)
    }
}
