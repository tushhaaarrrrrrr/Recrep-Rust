use crate::{commands::common::{map_from_pairs, reply_ephemeral_and_track, submit_form, upload_screenshot_urls}, models::FormTable, validation::choices::DifficultyToObtain, BotError};
use poise::serenity_prelude::Attachment;
use serde_json::Value;

/// Submit a resource supply record documenting items collected or crafted for community projects.
#[poise::command(slash_command)]
pub async fn supplier(
    ctx: crate::Context<'_>,
    supplied_item: String,
    quantity: i64,
    difficulty_to_obtain: DifficultyToObtain,
    time_spent: String,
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
        ("supplied_item", Value::from(supplied_item)),
        ("quantity", Value::from(quantity)),
        ("difficulty_to_obtain", Value::from(difficulty_to_obtain.as_str())),
        ("time_spent", Value::from(time_spent)),
    ]);
    let id = submit_form(&ctx, FormTable::Supplier, fields, screenshots).await?;
    reply_ephemeral_and_track(&ctx, FormTable::Supplier, id, format!("✅ Supplier report submitted as **{}**.", FormTable::Supplier.display_id(id))).await?;
    Ok(())
}
