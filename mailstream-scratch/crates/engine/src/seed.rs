use crate::model::{Account, Address, Attachment, MessageBody, MessageEnvelope, Provider};
use crate::provider::{MailProvider, ProviderError};
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug, Clone, Default)]
pub struct SeedConfig {
    pub delay_ms: u64,
    pub fail_with: Option<String>,
}

pub struct SeedProvider {
    config: SeedConfig,
    accounts: Vec<Account>,
    envelopes: Vec<MessageEnvelope>,
    // Khóa là (account_id, message_id) để không bao giờ đè nhau khi trùng ID giữa 2 tài khoản
    bodies: HashMap<(String, String), MessageBody>,
}

impl Default for SeedProvider {
    fn default() -> Self {
        Self::new(SeedConfig::default())
    }
}

impl SeedProvider {
    pub fn new(config: SeedConfig) -> Self {
        let accounts = vec![
            Account {
                id: "acc-personal".to_string(),
                email: "nam@gmail.com".to_string(),
                provider: Provider::Seed,
                display_name: Some("Nam Cá Nhân".to_string()),
            },
            Account {
                id: "acc-work".to_string(),
                email: "nam@company.com".to_string(),
                provider: Provider::Seed,
                display_name: Some("Nam Công Việc".to_string()),
            },
        ];

        let mut envelopes = Vec::with_capacity(20);
        let mut bodies = HashMap::new();

        // 1) Hai thư CỐ TÌNH TRÙNG ID ("msg-shared-01") ở 2 tài khoản khác nhau
        let shared_cases = [
            (
                "acc-personal",
                "Hóa đơn điện tháng 12",
                "Mã thanh toán cá nhân: 9911",
            ),
            ("acc-work", "Báo cáo Sprint Q4", "Tài liệu nội bộ công ty"),
        ];
        for (idx, (acc_id, subj, text)) in shared_cases.into_iter().enumerate() {
            let msg_id = "msg-shared-01".to_string();
            envelopes.push(MessageEnvelope {
                account_id: acc_id.to_string(),
                id: msg_id.clone(),
                thread_id: format!("thr-shared-{idx}"),
                from: Address {
                    name: Some("System".into()),
                    email: "noreply@example.com".into(),
                },
                to: vec![],
                cc: vec![],
                subject: Some(subj.to_string()),
                snippet: text.to_string(),
                date: 1_734_500_000 + idx as i64 * 100,
                is_unread: true,
                is_starred: idx == 0,
                labels: vec!["INBOX".to_string()],
            });
            bodies.insert(
                (acc_id.to_string(), msg_id),
                MessageBody {
                    text_plain: Some(text.to_string()),
                    text_html: Some(format!("<p>{text}</p>")),
                    attachments: vec![],
                },
            );
        }

        // 2) Sinh tiếp 18 thư còn lại (11 thư cho acc-personal, 7 thư cho acc-work) -> tổng đúng 20 thư
        for i in 1..=18usize {
            let acc_id = if i <= 11 { "acc-personal" } else { "acc-work" };
            let msg_id = format!("msg-{i:03}");
            // Tạo 1 hội thoại 3 thư chung thread_id ("thr-project") cho i = 1, 2, 3
            let thread_id = if i <= 3 {
                "thr-project".to_string()
            } else {
                format!("thr-{i:03}")
            };

            let (subject, plain, html, attachments) = match i {
                4 => (
                    "Mã xác thực OTP đăng nhập",
                    "Mã OTP của bạn là 482910 (hết hạn sau 5 phút).",
                    "<p>Mã OTP của bạn là <b>482910</b>.</p>",
                    vec![],
                ),
                5 => (
                    "Mời họp: Review Kiến trúc",
                    "Thời gian: 10:00 sáng mai.",
                    "<p>Thời gian: <strong>10:00 sáng mai</strong>.</p>",
                    vec![Attachment {
                        id: "att-ics-1".into(),
                        filename: "invite.ics".into(),
                        mime_type: "text/calendar".into(),
                        size_bytes: 512,
                    }],
                ),
                6 => (
                    "Rust Weekly #580",
                    "Bản tin Rust tuần này có nhiều bài hay về Tokio.",
                    "<h2>Rust Weekly</h2><p>Bài hay về <em>Tokio</em>.</p>",
                    vec![],
                ),
                _ => (
                    &*format!("Thư mẫu số {i}"),
                    &*format!("Nội dung văn bản của thư {i}."),
                    &*format!("<p>Nội dung HTML của thư <b>{i}</b>.</p>"),
                    vec![],
                ),
            };

            envelopes.push(MessageEnvelope {
                account_id: acc_id.to_string(),
                id: msg_id.clone(),
                thread_id,
                from: Address {
                    name: Some(format!("Sender {i}")),
                    email: format!("sender{i}@example.com"),
                },
                to: vec![],
                cc: vec![],
                subject: Some(subject.to_string()),
                snippet: plain.to_string(),
                date: 1_734_500_000 + i as i64 * 60,
                is_unread: i % 2 == 1,
                is_starred: i % 5 == 0,
                labels: vec!["INBOX".to_string()],
            });
            bodies.insert(
                (acc_id.to_string(), msg_id),
                MessageBody {
                    text_plain: Some(plain.to_string()),
                    text_html: Some(html.to_string()),
                    attachments,
                },
            );
        }

        // Sắp xếp cố định mới nhất lên đầu
        envelopes.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.id.cmp(&b.id)));

        Self {
            config,
            accounts,
            envelopes,
            bodies,
        }
    }

    fn simulate_network(&self) -> Result<(), ProviderError> {
        if self.config.delay_ms > 0 {
            std::thread::sleep(Duration::from_millis(self.config.delay_ms));
        }
        if let Some(err) = &self.config.fail_with {
            return Err(ProviderError::Network(err.clone()));
        }
        Ok(())
    }
}

impl MailProvider for SeedProvider {
    fn accounts(&self) -> Result<Vec<Account>, ProviderError> {
        self.simulate_network()?;
        Ok(self.accounts.clone())
    }

    fn list_messages(&self, account_id: &str) -> Result<Vec<MessageEnvelope>, ProviderError> {
        self.simulate_network()?;
        if !self.accounts.iter().any(|a| a.id == account_id) {
            return Err(ProviderError::AccountNotFound(account_id.to_string()));
        }
        Ok(self
            .envelopes
            .iter()
            .filter(|m| m.account_id == account_id)
            .cloned()
            .collect())
    }

    fn get_message(
        &self,
        account_id: &str,
        message_id: &str,
    ) -> Result<MessageBody, ProviderError> {
        self.simulate_network()?;
        self.bodies
            .get(&(account_id.to_string(), message_id.to_string()))
            .cloned()
            .ok_or_else(|| ProviderError::MessageNotFound {
                account_id: account_id.to_string(),
                message_id: message_id.to_string(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_seed_20_messages_and_shared_id_across_accounts() {
        let p = SeedProvider::default();
        let accounts = p.accounts().unwrap();
        assert_eq!(accounts.len(), 2);

        let personal = p.list_messages("acc-personal").unwrap();
        let work = p.list_messages("acc-work").unwrap();
        assert_eq!(personal.len(), 12);
        assert_eq!(work.len(), 8);
        assert_eq!(personal.len() + work.len(), 20);

        // Hai thư trùng ID ("msg-shared-01") ở 2 tài khoản phải trả về nội dung khác nhau
        let b_personal = p.get_message("acc-personal", "msg-shared-01").unwrap();
        let b_work = p.get_message("acc-work", "msg-shared-01").unwrap();
        assert_ne!(b_personal.text_plain, b_work.text_plain);
    }

    #[test]
    fn test_seed_is_deterministic() {
        let p1 = SeedProvider::default();
        let p2 = SeedProvider::default();

        let l1 = p1.list_messages("acc-personal").unwrap();
        let l2 = p2.list_messages("acc-personal").unwrap();
        assert_eq!(l1, l2);

        let unread1 = l1.iter().filter(|m| m.is_unread).count();
        let unread2 = l2.iter().filter(|m| m.is_unread).count();
        assert_eq!(unread1, unread2);

        let b1 = p1.get_message("acc-personal", &l1[0].id).unwrap();
        let b2 = p2.get_message("acc-personal", &l2[0].id).unwrap();
        assert_eq!(b1, b2);
    }

    #[test]
    fn test_seed_error_and_not_found() {
        let failing = SeedProvider::new(SeedConfig {
            delay_ms: 0,
            fail_with: Some("offline".to_string()),
        });
        assert!(matches!(failing.accounts(), Err(ProviderError::Network(_))));

        let ok = SeedProvider::default();
        assert!(matches!(
            ok.get_message("acc-personal", "khong-ton-tai"),
            Err(ProviderError::MessageNotFound { .. })
        ));
    }
}
