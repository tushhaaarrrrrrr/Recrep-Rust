use crate::models::{GuildConfigRow, LeaderboardRow, StaffRole, UserStatCounts};
use dashmap::DashMap;
use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

#[derive(Clone)]
pub struct AppCache {
    guild_configs: Arc<DashMap<u64, CacheEntry<GuildConfigRow>>>,
    user_roles: Arc<DashMap<u64, CacheEntry<Vec<StaffRole>>>>,
    leaderboards: Arc<DashMap<String, CacheEntry<Vec<LeaderboardRow>>>>,
    form_counts: Arc<DashMap<u64, CacheEntry<UserStatCounts>>>,
    rate_limits: Arc<DashMap<String, RateBucket>>,
    task_runs: Arc<DashMap<String, Instant>>,
    hits: Arc<AtomicU64>,
    misses: Arc<AtomicU64>,
}

#[derive(Clone)]
struct CacheEntry<T> {
    value: T,
    expires_at: Instant,
}

#[derive(Clone)]
struct RateBucket {
    tokens: f64,
    last_refill: Instant,
}

impl<T: Clone> CacheEntry<T> {
    fn new(value: T, ttl: Duration) -> Self {
        Self { value, expires_at: Instant::now() + ttl }
    }

    fn get(&self) -> Option<&T> {
        if Instant::now() < self.expires_at {
            Some(&self.value)
        } else {
            None
        }
    }
}

impl RateBucket {
    fn new(capacity: u32) -> Self {
        Self { tokens: capacity as f64, last_refill: Instant::now() }
    }
}

impl AppCache {
    pub fn new() -> Self {
        Self {
            guild_configs: Arc::new(DashMap::new()),
            user_roles: Arc::new(DashMap::new()),
            leaderboards: Arc::new(DashMap::new()),
            form_counts: Arc::new(DashMap::new()),
            rate_limits: Arc::new(DashMap::new()),
            task_runs: Arc::new(DashMap::new()),
            hits: Arc::new(AtomicU64::new(0)),
            misses: Arc::new(AtomicU64::new(0)),
        }
    }

    fn record_hit(&self) { self.hits.fetch_add(1, Ordering::Relaxed); }
    fn record_miss(&self) { self.misses.fetch_add(1, Ordering::Relaxed); }

    fn rate_key(user_id: u64, action: &str) -> String {
        format!("{user_id}:{action}")
    }

    pub fn try_acquire_rate_limit(&self, user_id: u64, action: &str, capacity: u32, refill_per_sec: f64) -> bool {
        let key = Self::rate_key(user_id, action);
        let now = Instant::now();
        let mut bucket = self.rate_limits.entry(key).or_insert_with(|| RateBucket::new(capacity));
        let elapsed = now.duration_since(bucket.last_refill).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * refill_per_sec).min(capacity as f64);
        bucket.last_refill = now;
        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            self.record_hit();
            true
        } else {
            self.record_miss();
            false
        }
    }

    pub fn get_guild_config(&self, guild_id: u64) -> Option<GuildConfigRow> {
        match self.guild_configs.get(&guild_id).and_then(|e| e.get().cloned()) {
            Some(v) => { self.record_hit(); Some(v) }
            None => { self.record_miss(); None }
        }
    }

    pub fn set_guild_config(&self, guild_id: u64, config: GuildConfigRow, ttl: Duration) {
        self.guild_configs.insert(guild_id, CacheEntry::new(config, ttl));
    }

    pub fn invalidate_guild_config(&self, guild_id: u64) {
        self.guild_configs.remove(&guild_id);
    }

    pub fn get_user_roles(&self, user_id: u64) -> Option<Vec<StaffRole>> {
        match self.user_roles.get(&user_id).and_then(|e| e.get().cloned()) {
            Some(v) => { self.record_hit(); Some(v) }
            None => { self.record_miss(); None }
        }
    }

    pub fn set_user_roles(&self, user_id: u64, roles: Vec<StaffRole>, ttl: Duration) {
        self.user_roles.insert(user_id, CacheEntry::new(roles, ttl));
    }

    pub fn invalidate_user_roles(&self, user_id: u64) {
        self.user_roles.remove(&user_id);
    }

    pub fn get_leaderboard(&self, key: &str) -> Option<Vec<LeaderboardRow>> {
        match self.leaderboards.get(key).and_then(|e| e.get().cloned()) {
            Some(v) => { self.record_hit(); Some(v) }
            None => { self.record_miss(); None }
        }
    }

    pub fn set_leaderboard(&self, key: &str, data: Vec<LeaderboardRow>, ttl: Duration) {
        self.leaderboards.insert(key.to_string(), CacheEntry::new(data, ttl));
    }

    pub fn clear_leaderboards(&self) {
        self.leaderboards.clear();
    }


    pub fn record_task_run(&self, task: &str) {
        self.task_runs.insert(task.to_string(), Instant::now());
    }

    pub fn task_last_run_age(&self, task: &str) -> Option<Duration> {
        self.task_runs.get(task).map(|entry| entry.elapsed())
    }

    pub fn set_form_counts(&self, user_id: u64, counts: UserStatCounts, ttl: Duration) {
        self.form_counts.insert(user_id, CacheEntry::new(counts, ttl));
    }

    pub fn get_form_counts(&self, user_id: u64) -> Option<UserStatCounts> {
        match self.form_counts.get(&user_id).and_then(|e| e.get().cloned()) {
            Some(v) => { self.record_hit(); Some(v) }
            None => { self.record_miss(); None }
        }
    }

    pub fn invalidate_form_counts(&self, user_id: u64) {
        self.form_counts.remove(&user_id);
    }

    pub fn stats(&self) -> (usize, usize, usize, usize, u64, u64) {
        (
            self.guild_configs.len(),
            self.user_roles.len(),
            self.leaderboards.len(),
            self.form_counts.len(),
            self.hits.load(Ordering::Relaxed),
            self.misses.load(Ordering::Relaxed),
        )
    }
}

impl Default for AppCache {
    fn default() -> Self {
        Self::new()
    }
}
