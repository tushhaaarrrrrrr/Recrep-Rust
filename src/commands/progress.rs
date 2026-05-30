use crate::{commands::common::{map_from_pairs, reply_ephemeral_and_track, submit_form, upload_screenshot_urls}, models::FormTable, services::payment_calc::parse_hours, validation::{choices::ProjectType, text::{parse_discord_mention_ids, validate_text}}, BotError};
use poise::serenity_prelude::Attachment;
use serde_json::Value;

/// Document project progress with time spent, project updates, and completion evidence.
#[poise::command(slash_command)]
pub async fn progress(
    ctx: crate::Context<'_>,
    project_name: String,
    project_type: ProjectType,
    time_spent: String,
    note: Option<String>,
    helper: Option<String>,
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
    let helpers = helper.clone().unwrap_or_default();
    let helper_ids: Vec<u64> = parse_discord_mention_ids(&helpers);
    let helper_ids_value = serde_json::to_value(helper_ids).map_err(|e| BotError::Internal(e.into()))?;
    let fields = map_from_pairs([
        ("project_name", Value::from(validate_text(&project_name, "project_name", 1, 200).map_err(|e| BotError::Validation(vec![e]))?)),
        ("project_type", Value::from(project_type.as_str())),
        ("time_spent", Value::from(time_spent.trim())),
        ("note", Value::from(note.unwrap_or_default())),
        ("helper_mentions", Value::from(helpers)),
        ("hours_parsed", Value::from(parse_hours(&time_spent))),
        ("helper_ids", helper_ids_value),
    ]);
    let id = submit_form(&ctx, FormTable::ProgressReport, fields, screenshots).await?;
    reply_ephemeral_and_track(&ctx, FormTable::ProgressReport, id, format!("✅ Progress report submitted as **{}**.", FormTable::ProgressReport.display_id(id))).await?;
    Ok(())
}
