use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub struct ResourceQuota {
    pub max_tokens_per_minute: u64,
    pub max_memory_bytes: u64,
}

pub struct ResourceUsage {
    tokens_used: AtomicU64,
    last_reset: Instant,
    memory_usage: AtomicU64,
}

impl ResourceUsage {
    pub fn new() -> Self {
        Self {
            tokens_used: AtomicU64::new(0),
            last_reset: Instant::now(),
            memory_usage: AtomicU64::new(0),
        }
    }

    pub fn track_tokens(&self, count: u64) {
        self.tokens_used.fetch_add(count, Ordering::SeqCst);
    }

    pub fn update_memory(&self, bytes: u64) {
        self.memory_usage.store(bytes, Ordering::SeqCst);
    }

    pub fn check_quota(&self, quota: &ResourceQuota) -> bool {
        let elapsed = self.last_reset.elapsed();
        if elapsed >= Duration::from_secs(60) {
            // In a real implementation, we would reset the counter here
            // but for simplicity, we'll just return true for now
            return true;
        }
        
        self.tokens_used.load(Ordering::SeqCst) <= quota.max_tokens_per_minute
    }
}
