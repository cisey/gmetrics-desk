//! Bounded read-only retries and shared cancellation; no live credentials required for tests.
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
pub const CANCELLED: &str = "İşlem kullanıcı tarafından durduruldu";
pub const MAX_RETRIES: usize = 2;
pub const REQUEST_TIMEOUT_SECS: u64 = 12;
const MAX_WAIT: Duration = Duration::from_secs(10);
#[derive(Clone, Default)]
pub struct Control(Arc<AtomicBool>);
impl Control {
    pub fn new(flag: Arc<AtomicBool>) -> Self {
        Self(flag)
    }
    pub fn cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
    pub fn check(&self) -> Result<(), String> {
        if self.cancelled() {
            Err(CANCELLED.into())
        } else {
            Ok(())
        }
    }
    pub fn wait(&self, d: Duration) -> Result<(), String> {
        let end = Instant::now() + d;
        loop {
            self.check()?;
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            std::thread::sleep(left.min(Duration::from_millis(25)));
        }
    }
}
pub fn retry_delay(
    status: u16,
    attempt: usize,
    header: Option<&str>,
    now: chrono::DateTime<chrono::Utc>,
) -> Option<Duration> {
    if attempt >= MAX_RETRIES || !matches!(status, 429 | 500 | 502 | 503 | 504) {
        return None;
    }
    let delay = match header {
        Some(s) => {
            if let Ok(n) = s.trim().parse::<u64>() {
                Duration::from_secs(n)
            } else {
                let date = chrono::DateTime::parse_from_rfc2822(s)
                    .ok()?
                    .with_timezone(&chrono::Utc);
                (date - now).to_std().unwrap_or_default()
            }
        }
        None => Duration::from_secs(1 << attempt),
    };
    if delay > MAX_WAIT {
        None
    } else {
        Some(delay)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_retry_policy() {
        let now = chrono::Utc::now();
        assert_eq!(
            retry_delay(429, 0, Some("3"), now),
            Some(Duration::from_secs(3))
        );
        assert_eq!(retry_delay(503, 1, None, now), Some(Duration::from_secs(2)));
        assert_eq!(retry_delay(429, 0, Some("120"), now), None);
        assert_eq!(retry_delay(429, 2, Some("1"), now), None);
        assert_eq!(retry_delay(403, 0, None, now), None);
        assert_eq!(retry_delay(429, 0, Some("bad"), now), None);
        let then = chrono::DateTime::parse_from_rfc2822("Wed, 16 Dec 2026 07:00:00 +0000")
            .unwrap()
            .with_timezone(&chrono::Utc);
        assert_eq!(
            retry_delay(503, 0, Some("Wed, 16 Dec 2026 07:00:05 GMT"), then),
            Some(Duration::from_secs(5))
        );
    }
    #[test]
    fn cancellation_interrupts_wait() {
        let flag = Arc::new(AtomicBool::new(false));
        let c = Control::new(flag.clone());
        let start = Instant::now();
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(60));
            flag.store(true, Ordering::Release);
        });
        assert_eq!(c.wait(Duration::from_secs(5)), Err(CANCELLED.into()));
        t.join().unwrap();
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "cancelled wait took {:?}",
            start.elapsed()
        );
    }
}
