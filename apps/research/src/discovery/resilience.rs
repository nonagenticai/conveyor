//! Per-source rate limiting and circuit breaking, ported from the archived
//! `src/adapters/resilience.py`.
//!
//! The archived service never converted an upstream failure into an empty
//! result list: an empty list is the scientific claim "the source answered and
//! had nothing", while a failure means the source was never asked. The same
//! distinction is kept here: every adapter failure is an [`AdapterError`], and
//! the router records it in `sources_failed`.

use std::time::{Duration, Instant};

use tokio::sync::Mutex;

#[derive(Debug, thiserror::Error)]
pub enum AdapterError {
    /// The source answered but the answer could not be understood (a 4xx, a
    /// malformed body, an error document served with HTTP 200). A *missing*
    /// record is not this: that is `Ok(None)`.
    #[error("{source_name}: {message}")]
    Upstream {
        source_name: &'static str,
        message: String,
    },
    /// The circuit breaker has tripped; the source was never asked.
    #[error("{source_name}: circuit open")]
    CircuitOpen { source_name: &'static str },
}

impl AdapterError {
    pub fn upstream(source_name: &'static str, message: impl Into<String>) -> Self {
        Self::Upstream {
            source_name,
            message: message.into(),
        }
    }
}

/// A token bucket: `rate` tokens per second, replenished continuously, capped
/// at `burst`.
#[derive(Debug)]
struct Bucket {
    rate: f64,
    burst: f64,
    tokens: f64,
    last_refill: Instant,
}

#[derive(Debug)]
pub struct RateLimiter {
    bucket: Mutex<Bucket>,
}

impl RateLimiter {
    pub fn new(rate: f64, burst: u32) -> Self {
        let burst = burst.max(1) as f64;
        Self {
            bucket: Mutex::new(Bucket {
                rate,
                burst,
                tokens: burst,
                last_refill: Instant::now(),
            }),
        }
    }

    /// Wait until a token is available, then consume it.
    pub async fn acquire(&self) {
        let wait = {
            let mut bucket = self.bucket.lock().await;
            let now = Instant::now();
            let elapsed = now.duration_since(bucket.last_refill).as_secs_f64();
            bucket.tokens = (bucket.tokens + elapsed * bucket.rate).min(bucket.burst);
            bucket.last_refill = now;
            if bucket.tokens >= 1.0 {
                bucket.tokens -= 1.0;
                None
            } else {
                let wait = (1.0 - bucket.tokens) / bucket.rate;
                bucket.tokens = 0.0;
                Some(wait)
            }
        };
        if let Some(seconds) = wait {
            tokio::time::sleep(Duration::from_secs_f64(seconds.max(0.0))).await;
            // The sleep returned the bucket its token implicitly: the next
            // acquire recomputes from the clock.
            let mut bucket = self.bucket.lock().await;
            bucket.last_refill = Instant::now();
            bucket.tokens = bucket.tokens.max(0.0);
        }
    }
}

#[derive(Debug)]
struct BreakerState {
    threshold: u32,
    cooldown: Duration,
    consecutive_failures: u32,
    opened_at: Option<Instant>,
}

/// Opens after `threshold` consecutive failures; half-opens after `cooldown`,
/// letting one attempt through (which either closes or re-opens it).
#[derive(Debug)]
pub struct CircuitBreaker {
    state: Mutex<BreakerState>,
}

impl CircuitBreaker {
    pub fn new(threshold: u32, cooldown: Duration) -> Self {
        Self {
            state: Mutex::new(BreakerState {
                threshold: threshold.max(1),
                cooldown,
                consecutive_failures: 0,
                opened_at: None,
            }),
        }
    }

    pub async fn is_open(&self) -> bool {
        let mut state = self.state.lock().await;
        match state.opened_at {
            None => false,
            Some(opened_at) if opened_at.elapsed() > state.cooldown => {
                // Half-open: allow one attempt. Clearing the timestamp makes a
                // failed attempt re-open it immediately on the next failure.
                state.opened_at = None;
                false
            }
            Some(_) => true,
        }
    }

    pub async fn record_success(&self) {
        let mut state = self.state.lock().await;
        state.consecutive_failures = 0;
        state.opened_at = None;
    }

    pub async fn record_failure(&self) {
        let mut state = self.state.lock().await;
        state.consecutive_failures += 1;
        if state.consecutive_failures >= state.threshold {
            state.opened_at = Some(Instant::now());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_breaker_opens_after_the_threshold_and_reports_open() {
        let breaker = CircuitBreaker::new(2, Duration::from_secs(60));
        assert!(!breaker.is_open().await);
        breaker.record_failure().await;
        assert!(!breaker.is_open().await);
        breaker.record_failure().await;
        assert!(breaker.is_open().await);
        breaker.record_success().await;
        assert!(!breaker.is_open().await);
    }

    #[tokio::test]
    async fn the_breaker_half_opens_after_the_cooldown() {
        let breaker = CircuitBreaker::new(1, Duration::from_millis(10));
        breaker.record_failure().await;
        assert!(breaker.is_open().await);
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(
            !breaker.is_open().await,
            "cooldown elapsed: one attempt allowed"
        );
    }
}
