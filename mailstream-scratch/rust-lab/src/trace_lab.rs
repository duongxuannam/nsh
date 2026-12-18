use std::fmt;
use std::time::{Duration, Instant};
use tracing::{Instrument, info, info_span, warn};

pub struct MailRequest {
    pub request_id: String,
    pub access_token: String,
    pub body: String,
    pub simulated_delay_ms: u64,
}

// Tự cài đặt Debug để nếu ai đó log `{:?}` thì token và nội dung thư vẫn bị che!
impl fmt::Debug for MailRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MailRequest")
            .field("request_id", &self.request_id)
            .field("access_token", &"[REDACTED]")
            .field("body_len", &self.body.len())
            .field("simulated_delay_ms", &self.simulated_delay_ms)
            .finish()
    }
}

pub async fn handle_request(req: &MailRequest, slow_threshold_ms: u64) {
    let span = info_span!("mail_request", request_id = %req.request_id);

    async move {
        let start = Instant::now();
        info!(?req, "starting request");

        tokio::time::sleep(Duration::from_millis(req.simulated_delay_ms)).await;

        let elapsed_ms = start.elapsed().as_millis() as u64;
        if elapsed_ms >= slow_threshold_ms {
            warn!(elapsed_ms, "slow response detected");
        } else {
            info!(elapsed_ms, "request completed");
        }
    }
    .instrument(span)
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;
    use std::sync::{Arc, Mutex};
    use tracing_subscriber::fmt::MakeWriter;

    #[derive(Clone)]
    struct BufWriter(Arc<Mutex<Vec<u8>>>);

    impl io::Write for BufWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'a> MakeWriter<'a> for BufWriter {
        type Writer = Self;
        fn make_writer(&'a self) -> Self::Writer {
            self.clone()
        }
    }

    #[tokio::test]
    async fn test_tracing_finds_slow_request_and_redacts_secrets() {
        let buf = Arc::new(Mutex::new(Vec::new()));
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(BufWriter(Arc::clone(&buf)))
            .finish();

        // Dùng set_default để subscriber chỉ áp dụng riêng trong scope test này
        let _guard = tracing::subscriber::set_default(subscriber);

        let fast = MailRequest {
            request_id: "req-fast-01".to_string(),
            access_token: "ya29.SECRET_TOKEN_1".to_string(),
            body: "Nội dung bí mật 1".to_string(),
            simulated_delay_ms: 2,
        };
        let slow = MailRequest {
            request_id: "req-slow-99".to_string(),
            access_token: "ya29.SECRET_TOKEN_2".to_string(),
            body: "Nội dung bí mật 2".to_string(),
            simulated_delay_ms: 30,
        };

        handle_request(&fast, 20).await;
        handle_request(&slow, 20).await;

        let logs = String::from_utf8(buf.lock().unwrap().clone()).unwrap();
        assert!(logs.contains("req-slow-99"));
        assert!(logs.contains("slow response detected"));
        assert!(!logs.contains("SECRET_TOKEN"));
        assert!(!logs.contains("Nội dung bí mật"));
    }
}
