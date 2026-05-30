use crate::{commands::common::{ensure_level, map_from_pairs, reply_ephemeral_and_track, submit_form, upload_screenshot_urls}, db::lookup, models::FormTable, validation::text::{normalize_discord_username, validate_minecraft_username}, BotError};
use poise::serenity_prelude::Attachment;
use serde_json::Value;

/// Submit a new player recruitment application with player details and verification screenshots.
#[poise::command(slash_command)]
pub async fn recruitment(
    ctx: crate::Context<'_>,
    ingame_username: String,
    nickname: String,
    discord_username: Option<String>,
    age: Option<String>,
    plots: Option<i64>,
    referred_by: Option<String>,
    screenshot1: Option<Attachment>,
    screenshot2: Option<Attachment>,
    screenshot3: Option<Attachment>,
    screenshot4: Option<Attachment>,
    screenshot5: Option<Attachment>,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    ensure_level(ctx.data(), ctx.author().id.get(), 1).await?;
    let ingame_username = validate_minecraft_username(&ingame_username).map_err(|e| BotError::Validation(vec![e]))?;
    let screenshots = upload_screenshot_urls(ctx.data(), &[
        screenshot1, screenshot2, screenshot3, screenshot4, screenshot5
    ].into_iter().flatten().collect::<Vec<_>>()).await?;
    let duplicate = lookup::recent_recruitment_duplicate(&ctx.data().pool, &ingame_username).await.unwrap_or(false);

    // Normalize the discord field: extract a snowflake ID if possible, and
    // store the canonical `<@id>` mention (or plain username text) in the
    // discord_username column.
    let (discord_user_id, discord_display) = discord_username
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(normalize_discord_username)
        .unwrap_or((None, String::new()));

    let mut fields = map_from_pairs([
        ("ingame_username", Value::from(ingame_username.clone())),
        ("nickname", Value::from(nickname.trim())),
        ("plots", Value::from(plots.unwrap_or(2))),
        ("discord_username", Value::from(discord_display)),
        ("age", Value::from(age.unwrap_or_default())),
        ("referred_by", Value::from(referred_by.unwrap_or_default())),
    ]);
    if let Some(uid) = discord_user_id {
        fields.insert("discord_user_id".into(), Value::from(uid as i64));
    }

    let id = submit_form(&ctx, FormTable::Recruitment, fields, screenshots).await?;
    let mut msg = format!("Recruitment submitted as {}", FormTable::Recruitment.display_id(id));
    if duplicate {
        msg.push_str(" ⚠️ Possible duplicate: a recent approved recruitment already exists for this username.");
    }
    if discord_user_id.is_none() && discord_username.as_deref().map(|s| !s.trim().is_empty()).unwrap_or(false) {
        msg.push_str("\n⚠️ Discord username was saved as text — no user ID could be extracted. Player role will not be auto-assigned on approval.");
    }
    reply_ephemeral_and_track(&ctx, FormTable::Recruitment, id, msg).await?;
    Ok(())
}
