use crate::{BotError, Config};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;

pub type DbPool = PgPool;

pub async fn create_pool(config: &Config) -> Result<PgPool, BotError> {
    let pool = PgPoolOptions::new()
        .max_connections(config.db_max_connections)
        .min_connections(config.db_min_connections)
        .acquire_timeout(Duration::from_secs(config.db_connect_timeout_secs))
        .connect(&config.database_url)
        .await?;
    Ok(pool)
}
