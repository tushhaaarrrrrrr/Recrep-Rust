use crate::Data;
use std::time::Duration;
use tracing::info;

pub fn spawn(data: Data) {
    tokio::spawn(async move {
        loop {
            data.cache.clear_leaderboards();
            info!("stat cache refreshed");
            data.cache.record_task_run("stat_cache_refresh");
            tokio::time::sleep(Duration::from_secs(data.config.stat_cache_ttl_secs)).await;
        }
    });
}
