use std::collections::HashSet;

use tokio::task::JoinSet;

use crate::model::Message;

fn process_account_messages(raw_json: &str) -> Result<Vec<Message>, String> {
    let messages: Vec<Message> =
        serde_json::from_str(raw_json).map_err(|err| format!("Invalid JSON: {err}"))?;

    let mut seen_ids = HashSet::new();
    let mut unread: Vec<Message> = messages
        .into_iter()
        .filter(|msg| msg.is_unread)
        .filter(|msg| seen_ids.insert(msg.id.clone()))
        .collect();

    unread.sort_by(|a, b| b.sent_at.cmp(&a.sent_at));
    Ok(unread)
}

pub async fn sync_unread_by_account(
    inputs: Vec<(&str, &str)>,
) -> Vec<(String, Result<Vec<Message>, String>)> {
    let mut set = JoinSet::new();

    for (idx, (account, raw_json)) in inputs.into_iter().enumerate() {
        let account = account.to_string();
        let raw_json = raw_json.to_string();

        set.spawn(async move {
            let result = process_account_messages(&raw_json);
            (idx, account, result)
        });
    }

    let mut indexed_results = Vec::new();
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok(item) => indexed_results.push(item),
            Err(err) => indexed_results.push((
                usize::MAX,
                String::new(),
                Err(format!("Task failed: {err}")),
            )),
        }
    }

    indexed_results.sort_by_key(|(idx, _, _)| *idx);
    indexed_results
        .into_iter()
        .map(|(_, account, result)| (account, result))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_empty_messages_json() {
        let inputs = vec![("work@example.com", "[]")];
        let results = sync_unread_by_account(inputs).await;

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0, "work@example.com");
        assert_eq!(results[0].1, Ok(vec![]));
    }

    #[tokio::test]
    async fn test_dedup_keep_first_filter_unread_and_sort_desc() {
        let json = r#"[
            {
                "id": "m-1",
                "subject": "Đọc rồi",
                "mailbox": "Inbox",
                "is_unread": false,
                "is_starred": false,
                "sent_at": 500
            },
            {
                "id": "m-2",
                "subject": "Bản đầu tiên",
                "mailbox": "Inbox",
                "is_unread": true,
                "is_starred": false,
                "sent_at": 100
            },
            {
                "id": "m-2",
                "subject": "Bản trùng bị bỏ",
                "mailbox": "Archive",
                "is_unread": true,
                "is_starred": true,
                "sent_at": 999
            },
            {
                "id": "m-3",
                "subject": "Mới nhất",
                "mailbox": "Inbox",
                "is_unread": true,
                "is_starred": false,
                "sent_at": 300
            }
        ]"#;

        let results = sync_unread_by_account(vec![("personal@example.com", json)]).await;
        assert_eq!(results.len(), 1);

        let (account, res) = &results[0];
        assert_eq!(account, "personal@example.com");

        let msgs = res.as_ref().expect("should succeed");
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].id, "m-3");
        assert_eq!(msgs[0].sent_at, 300);
        assert_eq!(msgs[1].id, "m-2");
        assert_eq!(msgs[1].subject.as_deref(), Some("Bản đầu tiên"));
        assert_eq!(msgs[1].sent_at, 100);
    }

    #[tokio::test]
    async fn test_one_account_invalid_json_others_succeed() {
        let valid_json = r#"[
            {
                "id": "ok-1",
                "subject": "Hợp lệ",
                "mailbox": "Inbox",
                "is_unread": true,
                "is_starred": false,
                "sent_at": 200
            }
        ]"#;
        let invalid_json = r#"{ "not": "a list" "#;

        let results = sync_unread_by_account(vec![
            ("broken@example.com", invalid_json),
            ("ok@example.com", valid_json),
        ])
        .await;

        assert_eq!(results.len(), 2);
        assert_eq!(results[0].0, "broken@example.com");
        assert!(results[0].1.is_err());

        assert_eq!(results[1].0, "ok@example.com");
        let ok_msgs = results[1]
            .1
            .as_ref()
            .expect("second account should succeed");
        assert_eq!(ok_msgs.len(), 1);
        assert_eq!(ok_msgs[0].id, "ok-1");
    }
}
