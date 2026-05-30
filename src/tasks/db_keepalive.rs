use crate::Data;
use serenity::client::Context;
use std::time::Duration;
use tracing::debug;

pub fn spawn(_ctx: Context, data: Data) {
    tokio::spawn(async move {
        loop {
            if let Err(e) = sqlx::query("SELECT 1").execute(&data.pool).await {
                tracing::error!(error = %e, "db keepalive failed");
            } else {
                debug!("db pool health ok");
            }
            data.cache.record_task_run("db_keepalive");
            tokio::time::sleep(Duration::from_secs(240)).await;
        }
    });
}
