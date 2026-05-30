use crate::{services::mall_alerts, Data};
use serenity::client::Context;
use std::time::Duration;

pub fn spawn(ctx: Context, data: Data) {
    tokio::spawn(async move {
        loop {
            let _ = mall_alerts::run_once(&ctx, &data).await;
            data.cache.record_task_run("mall_alerts");
            tokio::time::sleep(Duration::from_secs(data.config.mall_alert_interval_secs)).await;
        }
    });
}
