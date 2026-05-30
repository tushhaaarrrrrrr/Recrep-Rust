pub mod cache;
pub mod commands;
pub mod config;
pub mod db;
pub mod embeds;
pub mod error;
pub mod interactions;
pub mod models;
pub mod services;
pub mod tasks;
pub mod validation;

use aws_sdk_s3::Client as S3Client;
use reqwest::Client as HttpClient;
use once_cell::sync::Lazy;
use sqlx::PgPool;
use std::time::Instant;

pub use config::Config;
pub use error::BotError;

#[derive(Clone)]
pub struct Data {
    pub pool: PgPool,
    pub cache: cache::AppCache,
    pub config: Config,
    pub http_client: HttpClient,
    pub s3_client: S3Client,
}

pub type Context<'a> = poise::Context<'a, Data, BotError>;

pub static START_TIME: Lazy<Instant> = Lazy::new(Instant::now);

pub fn discord_intents() -> serenity::model::gateway::GatewayIntents {
    serenity::model::gateway::GatewayIntents::GUILDS
        | serenity::model::gateway::GatewayIntents::GUILD_MEMBERS
        | serenity::model::gateway::GatewayIntents::GUILD_MESSAGES
        | serenity::model::gateway::GatewayIntents::MESSAGE_CONTENT
        | serenity::model::gateway::GatewayIntents::DIRECT_MESSAGES
}
