use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::Duration,
};

use tokio::{
    sync::{Mutex, RwLock, Semaphore, mpsc},
    task::JoinSet,
};

pub async fn fetch_batch_limited(total: usize, limit: usize) -> (Vec<String>, usize) {
    let sem = Arc::new(Semaphore::new(limit));
    let in_flight = Arc::new(AtomicUsize::new(0));
    let max_in_flight = Arc::new(AtomicUsize::new(0));
    let mut set = JoinSet::new();

    for i in 0..total {
        let sem = Arc::clone(&sem);
        let in_flight = Arc::clone(&in_flight);
        let max_in_flight = Arc::clone(&max_in_flight);

        set.spawn(async move {
            // 1. Xin 1 "giấy phép" từ Semaphore; nếu đủ `limit` task đang chạy thì chờ ở đây
            let _permit = sem.acquire_owned().await.expect("semaphore closed");

            // 2. Ghi nhận số task đang chạy đồng thời và cập nhật đỉnh cao nhất
            let cur = in_flight.fetch_add(1, Ordering::SeqCst) + 1;
            max_in_flight.fetch_max(cur, Ordering::SeqCst);

            // 3. Giả lập độ trễ mạng 5ms khi gọi API tải thư
            tokio::time::sleep(Duration::from_millis(5)).await;

            // 4. Giảm bộ đếm trước khi kết thúc (và `_permit` tự trả lại khi drop)
            in_flight.fetch_sub(1, Ordering::SeqCst);
            format!("msg-{i}")
        });
    }

    let mut results = Vec::with_capacity(total);
    while let Some(res) = set.join_next().await {
        results.push(res.expect("task panicked"));
    }

    (results, max_in_flight.load(Ordering::SeqCst))
}

/// Spawn `tasks` tác vụ, mỗi tác vụ cộng 1 vào bộ đếm dùng chung.
pub async fn increment_with_mutex(tasks: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let mut set = JoinSet::new();

    for _ in 0..tasks {
        let counter = Arc::clone(&counter);
        set.spawn(async move {
            // Mở block ngắn để giữ khóa ít thời gian nhất rồi nhả ngay
            {
                let mut guard = counter.lock().await;
                *guard += 1;
            }
            // Các lệnh .await khác (nếu có) đặt ngoài block để không giữ khóa qua await!
            tokio::time::sleep(Duration::from_millis(1)).await;
        });
    }

    while let Some(res) = set.join_next().await {
        res.expect("task panicked");
    }

    *counter.lock().await
}

/// Spawn `readers` tác vụ cùng đọc cache; trả về (số thư đọc được, số reader đọc CÙNG LÚC tối đa).
pub async fn concurrent_readers_rwlock(readers: usize) -> (usize, usize) {
    let cache = Arc::new(RwLock::new(vec![
        "Inbox: Hóa đơn".to_string(),
        "Inbox: Lịch họp".to_string(),
    ]));
    let active_readers = Arc::new(AtomicUsize::new(0));
    let max_readers = Arc::new(AtomicUsize::new(0));
    let mut set = JoinSet::new();

    for _ in 0..readers {
        let cache = Arc::clone(&cache);
        let active = Arc::clone(&active_readers);
        let max = Arc::clone(&max_readers);

        set.spawn(async move {
            // Nhiều task có thể giữ `.read().await` CÙNG MỘT LÚC!
            let guard = cache.read().await;
            let cur = active.fetch_add(1, Ordering::SeqCst) + 1;
            max.fetch_max(cur, Ordering::SeqCst);

            tokio::time::sleep(Duration::from_millis(15)).await;
            let len = guard.len();

            active.fetch_sub(1, Ordering::SeqCst);
            len
        });
    }

    let mut last_len = 0;
    while let Some(res) = set.join_next().await {
        last_len = res.expect("task panicked");
    }

    (last_len, max_readers.load(Ordering::SeqCst))
}

/// Khởi chạy worker nền gửi thông báo thư mới qua channel.
/// Khi đầu nhận (UI) bị drop, worker đặt `stopped = true` và tự thoát.
pub fn spawn_mail_worker(stopped: Arc<AtomicBool>) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel(16);

    tokio::spawn(async move {
        for i in 1usize.. {
            tokio::time::sleep(Duration::from_millis(5)).await;

            // Nếu Receiver (UI) đã đóng, `send` trả về Err -> dừng worker ngay
            if tx.send(format!("mail-{i}")).await.is_err() {
                stopped.store(true, Ordering::SeqCst);
                break;
            }
        }
    });

    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fetch_100_with_concurrency_limit() {
        let (ids, max_seen) = fetch_batch_limited(100, 8).await;
        assert_eq!(ids.len(), 100);
        // Phải chạy song song (> 1) nhưng không bao giờ vượt quá 8
        assert!(max_seen > 1 && max_seen <= 8, "max_seen = {max_seen}");
    }

    #[tokio::test]
    async fn test_limit_one_runs_sequentially() {
        let (ids, max_seen) = fetch_batch_limited(5, 1).await;
        assert_eq!(ids.len(), 5);
        assert_eq!(max_seen, 1);
    }

    #[tokio::test]
    async fn test_arc_mutex_counter() {
        let total = increment_with_mutex(50).await;
        assert_eq!(total, 50);
    }

    #[tokio::test]
    async fn test_rwlock_allows_parallel_readers() {
        let (len, max_readers) = concurrent_readers_rwlock(10).await;
        assert_eq!(len, 2);
        // RwLock phải cho phép nhiều hơn 1 reader đọc cùng lúc
        assert!(
            max_readers > 1,
            "expected > 1 parallel readers, got {max_readers}"
        );
    }

    #[tokio::test]
    async fn test_worker_stops_when_ui_closes() {
        let stopped = Arc::new(AtomicBool::new(false));
        let mut rx = spawn_mail_worker(Arc::clone(&stopped));

        // UI nhận 2 thông báo đầu bình thường
        assert_eq!(rx.recv().await.as_deref(), Some("mail-1"));
        assert_eq!(rx.recv().await.as_deref(), Some("mail-2"));
        assert!(!stopped.load(Ordering::SeqCst));

        // Giả lập người dùng đóng cửa sổ UI
        drop(rx);

        // Chờ một chút để worker chạy tới lần gửi tiếp theo và tự thoát
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(stopped.load(Ordering::SeqCst));
    }
}
