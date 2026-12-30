use std::collections::HashMap;

use scratch_engine::model::{Address, MessageEnvelope};

use crate::display::{AvatarBadge, avatar_for};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonSuggestion {
    pub name: String,
    pub email: String,
    pub avatar: AvatarBadge,
}

/// Tìm gợi ý người nhận từ lịch sử thư, ưu tiên khớp ở đầu tên/email, tối đa `limit` (1..=12).
pub fn search_contacts(
    envelopes: &[MessageEnvelope],
    query: &str,
    limit: usize,
) -> Vec<PersonSuggestion> {
    let limit = limit.clamp(1, 12);
    let q = query.trim().to_lowercase();

    // Gom danh bạ duy nhất theo email viết thường
    let mut by_email: HashMap<String, Address> = HashMap::new();
    for env in envelopes {
        for addr in std::iter::once(&env.from)
            .chain(env.to.iter())
            .chain(env.cc.iter())
        {
            let key = addr.email.trim().to_lowercase();
            if key.is_empty() {
                continue;
            }
            by_email
                .entry(key)
                .and_modify(|existing| {
                    if existing.name.is_none() && addr.name.is_some() {
                        existing.name = addr.name.clone();
                    }
                })
                .or_insert_with(|| addr.clone());
        }
    }

    let mut ranked: Vec<(u8, PersonSuggestion)> = by_email
        .into_values()
        .filter_map(|addr| {
            let name = addr.name.clone().unwrap_or_default();
            let name_low = name.to_lowercase();
            let email_low = addr.email.to_lowercase();

            let rank = if q.is_empty() {
                0
            } else if name_low.starts_with(&q) || email_low.starts_with(&q) {
                0 // Ưu tiên 1: Khớp ngay từ đầu chữ
            } else if name_low.contains(&q) || email_low.contains(&q) {
                1 // Ưu tiên 2: Khớp ở giữa
            } else {
                return None;
            };

            Some((
                rank,
                PersonSuggestion {
                    avatar: avatar_for(&addr),
                    name,
                    email: addr.email,
                },
            ))
        })
        .collect();

    ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.email.cmp(&b.1.email)));
    ranked.into_iter().take(limit).map(|(_, p)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use scratch_engine::provider::MailProvider;
    use scratch_engine::seed::SeedProvider;

    #[test]
    fn test_search_contacts_prefix_first_and_dedup() {
        let seed = SeedProvider::default();
        let mut all = seed.list_messages("acc-personal").unwrap();
        all.extend(seed.list_messages("acc-work").unwrap());

        let hits = search_contacts(&all, "sender1", 5);
        assert!(!hits.is_empty());
        assert!(hits[0].email.starts_with("sender1"));
        assert!(hits.len() <= 5);
    }
}
