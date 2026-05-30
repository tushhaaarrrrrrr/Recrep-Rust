use crate::{commands::common::{map_from_pairs, reply_ephemeral_and_track, submit_form, upload_screenshot_urls}, models::FormTable, validation::choices::EvictionReason, BotError};
use poise::serenity_prelude::Attachment;
use serde_json::Value;

/// Document property eviction proceedings including inactivity documentation and item inventory.
#[poise::command(slash_command)]
pub async fn eviction(
    ctx: crate::Context<'_>,
    ingame_owner: String,
    inactivity_period: String,
    inactivity_days: Option<i64>,
    items_stored: bool,
    eviction_reason: EvictionReason,
    screenshot1: Attachment,
    screenshot2: Option<Attachment>,
    screenshot3: Option<Attachment>,
    screenshot4: Option<Attachment>,
    screenshot5: Option<Attachment>,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    let screenshots = upload_screenshot_urls(ctx.data(), &[
        Some(screenshot1), screenshot2, screenshot3, screenshot4, screenshot5
    ].into_iter().flatten().collect::<Vec<_>>()).await?;
    let fields = map_from_pairs([
        ("ingame_owner", Value::from(ingame_owner)),
        ("inactivity_period", Value::from(inactivity_period)),
        ("inactivity_days", Value::from(inactivity_days.unwrap_or_default())),
        ("items_stored", Value::from(items_stored)),
        ("eviction_reason", Value::from(eviction_reason.as_str())),
    ]);
    let id = submit_form(&ctx, FormTable::EvictionReport, fields, screenshots).await?;
    reply_ephemeral_and_track(&ctx, FormTable::EvictionReport, id, format!("✅ Eviction report submitted as **{}**.", FormTable::EvictionReport.display_id(id))).await?;
    Ok(())
}
