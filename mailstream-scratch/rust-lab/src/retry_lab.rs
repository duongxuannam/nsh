use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Page {
    pub items: Vec<String>,
    pub next_cursor: Option<String>,
}

/// Server giả lập: trang 1 OK; trang 2 lỗi ở lần gọi đầu, thành công ở lần thử lại
/// (và cố tình trả trùng "m2" để kiểm tra logic chống trùng).
pub struct FlakyPagedServer {
    page2_attempts: AtomicUsize,
}

impl Default for FlakyPagedServer {
    fn default() -> Self {
        Self {
            page2_attempts: AtomicUsize::new(0),
        }
    }
}

impl FlakyPagedServer {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn fetch_page(&self, cursor: Option<&str>) -> Result<Page, String> {
        match cursor {
            None => Ok(Page {
                items: vec!["m1".to_string(), "m2".to_string()],
                next_cursor: Some("page-2".to_string()),
            }),
            Some("page-2") => {
                let attempt = self.page2_attempts.fetch_add(1, Ordering::SeqCst);
                if attempt == 0 {
                    Err("network timeout on page-2".to_string())
                } else {
                    Ok(Page {
                        items: vec!["m2".to_string(), "m3".to_string()],
                        next_cursor: None,
                    })
                }
            }
            Some(other) => Err(format!("unknown cursor: {other}")),
        }
    }
}

pub async fn fetch_all_with_retry(
    server: &FlakyPagedServer,
    max_retries: usize,
) -> Result<Vec<String>, String> {
    let mut cursor: Option<String> = None;
    let mut seen = HashSet::new();
    let mut result = Vec::new();

    loop {
        let mut attempts = 0;
        let page = loop {
            match server.fetch_page(cursor.as_deref()).await {
                Ok(p) => break p,
                Err(err) => {
                    if attempts >= max_retries {
                        return Err(err);
                    }
                    attempts += 1;
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            }
        };

        for id in page.items {
            // `seen.insert(id.clone())` trả về true nếu chưa từng thấy `id` này
            if seen.insert(id.clone()) {
                result.push(id);
            }
        }

        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_retry_page2_and_deduplicate() {
        let server = FlakyPagedServer::new();
        let items = fetch_all_with_retry(&server, 2)
            .await
            .expect("phải thành công sau retry");
        assert_eq!(items, vec!["m1", "m2", "m3"]);
    }

    #[tokio::test]
    async fn test_no_retry_fails_on_page2() {
        let server = FlakyPagedServer::new();
        let err = fetch_all_with_retry(&server, 0).await.unwrap_err();
        assert!(err.contains("page-2"));
    }
}
