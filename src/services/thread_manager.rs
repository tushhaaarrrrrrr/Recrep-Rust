use crate::BotError;
use serenity::all::{ChannelId, GuildId};
use serenity::builder::CreateThread;
use serenity::client::Context;
use serenity::model::channel::{AutoArchiveDuration, ChannelType};
use time::OffsetDateTime;

fn monthly_thread_suffix() -> String {
    match time::format_description::parse("[month repr:long] [year]") {
        Ok(format) => OffsetDateTime::now_utc()
            .format(&format)
            .unwrap_or_else(|_| "Unknown".to_string()),
        Err(_) => "Unknown".to_string(),
    }
}

pub async fn get_or_create_monthly_thread(
    ctx: &Context,
    guild_id: GuildId,
    channel_id: ChannelId,
    prefix: &str,
) -> Result<ChannelId, BotError> {
    let month = monthly_thread_suffix();
    let target_name = format!("{prefix} — {month}");

    if let Some(guild) = ctx.cache.guild(guild_id) {
        if let Some(existing) = guild.threads.iter().find(|t| t.name == target_name) {
            return Ok(existing.id);
        }
    }

    let thread = channel_id
        .create_thread(
            ctx.http.clone(),
            CreateThread::new(target_name)
                .kind(ChannelType::PublicThread)
                .auto_archive_duration(AutoArchiveDuration::OneWeek),
        )
        .await?;
    Ok(thread.id)
}
