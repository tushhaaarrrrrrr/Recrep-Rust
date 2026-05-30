use crate::{commands::common::{map_from_pairs, reply_ephemeral_and_track, submit_form, upload_screenshot_urls}, models::FormTable, validation::choices::ScrollType, BotError};
use poise::serenity_prelude::Attachment;
use serde_json::Value;

/// Document the completion of a community scroll project with inventory and evidence.
#[poise::command(slash_command)]
pub async fn scroll(
    ctx: crate::Context<'_>,
    scroll_type: ScrollType,
    items_stored: bool,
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
        ("scroll_type", Value::from(scroll_type.as_str())),
        ("items_stored", Value::from(items_stored)),
    ]);
    let id = submit_form(&ctx, FormTable::ScrollCompletion, fields, screenshots).await?;
    reply_ephemeral_and_track(&ctx, FormTable::ScrollCompletion, id, format!("✅ Scroll completion submitted as **{}**.", FormTable::ScrollCompletion.display_id(id))).await?;
    Ok(())
}
