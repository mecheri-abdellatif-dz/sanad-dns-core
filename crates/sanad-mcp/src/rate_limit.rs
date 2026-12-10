//! Rate limiting

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::debug;

/// Rate limiter - token bucket per session
pub struct RateLimiter {
    rps: u32,
    burst: u32,
    buckets: RwLock<HashMap<String, TokenBucket>>,
}

struct TokenBucket {
    tokens: f64,
    last_refill: Instant,
}

impl RateLimiter {
    pub fn new(rps: u32, burst: u32) -> Self {
        Self {
            rps,
            burst,
            buckets: RwLock::new(HashMap::new()),
        }
    }

    pub async fn check_limit(&self, session_id: &str) -> bool {
        let mut buckets = self.buckets.write().await;
        let now = Instant::now();
        let bucket = buckets
            .entry(session_id.to_string())
            .or_insert_with(|| TokenBucket {
                tokens: self.burst as f64,
                last_refill: now,
            });

        // Refill tokens based on elapsed time
        let elapsed = now.duration_since(bucket.last_refill).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * self.rps as f64).min(self.burst as f64);
        bucket.last_refill = now;

        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            true
        } else {
            debug!("Rate limit exceeded for session: {}", session_id);
            false
        }
    }
}
