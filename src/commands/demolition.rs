use crate::{commands::common::{map_from_pairs, reply_ephemeral_and_track, submit_form, upload_screenshot_urls}, models::FormTable, validation::choices::{Priority, RemovalStatus}, BotError};
use poise::serenity_prelude::Attachment;
use serde_json::Value;

/// Report the completion of a plot demolition with cleanup details and item storage information.
#[poise::command(slash_command)]
pub async fn report_demolition(
    ctx: crate::Context<'_>,
    ingame_username: String,
    removal_status: RemovalStatus,
    stashed_items: bool,
    plot_count: Option<i64>,
    reason: Option<String>,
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
        ("ingame_username", Value::from(ingame_username)),
        ("removal_status", Value::from(removal_status.as_str())),
        ("stashed_items", Value::from(stashed_items)),
        ("plot_count", Value::from(plot_count.unwrap_or_default())),
        ("reason", Value::from(reason.unwrap_or_default())),
    ]);
    let id = submit_form(&ctx, FormTable::DemolitionReport, fields, screenshots).await?;
    reply_ephemeral_and_track(&ctx, FormTable::DemolitionReport, id, format!("✅ Demolition report submitted as **{}**.", FormTable::DemolitionReport.display_id(id))).await?;
    Ok(())
}

/// Request the demolition of an abandoned or inactive plot with reasoning and priority level.
#[poise::command(slash_command)]
pub async fn request_demolition(
    ctx: crate::Context<'_>,
    ingame_username: String,
    reason: String,
    priority: Priority,
    screenshot1: Option<Attachment>,
    screenshot2: Option<Attachment>,
    screenshot3: Option<Attachment>,
    screenshot4: Option<Attachment>,
    screenshot5: Option<Attachment>,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    let screenshots = upload_screenshot_urls(ctx.data(), &[
        screenshot1, screenshot2, screenshot3, screenshot4, screenshot5
    ].into_iter().flatten().collect::<Vec<_>>()).await?;
    let fields = map_from_pairs([
        ("ingame_username", Value::from(ingame_username)),
        ("reason", Value::from(reason)),
        ("priority", Value::from(priority.as_str())),
    ]);
    let id = submit_form(&ctx, FormTable::DemolitionRequest, fields, screenshots).await?;
    reply_ephemeral_and_track(&ctx, FormTable::DemolitionRequest, id, format!("✅ Demolition request submitted as **{}**.", FormTable::DemolitionRequest.display_id(id))).await?;
    Ok(())
}
