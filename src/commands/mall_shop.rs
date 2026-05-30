use crate::{commands::common::{map_from_pairs, reply_ephemeral_and_track, submit_form, upload_screenshot_urls}, models::FormTable, validation::choices::PaymentFrequency, BotError};
use poise::serenity_prelude::Attachment;
use serde_json::Value;

/// Register a new mall shop with payment terms and operational details.
#[poise::command(slash_command)]
pub async fn mall_shop(
    ctx: crate::Context<'_>,
    ingame_name: String,
    amount_of_shops: i64,
    total_amount: f64,
    payment_frequency: PaymentFrequency,
    paid_periods: Option<i64>,
    banner_color: Option<String>,
    shop_number: Option<String>,
    notes: Option<String>,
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
        ("ingame_name", Value::from(ingame_name)),
        ("amount_of_shops", Value::from(amount_of_shops)),
        ("total_amount", Value::from(total_amount)),
        ("payment_frequency", Value::from(payment_frequency.as_str())),
        ("paid_periods", Value::from(paid_periods.unwrap_or(1))),
        ("banner_color", Value::from(banner_color.unwrap_or_default())),
        ("shop_number", Value::from(shop_number.unwrap_or_default())),
        ("notes", Value::from(notes.unwrap_or_default())),
    ]);
    let id = submit_form(&ctx, FormTable::MallShop, fields, screenshots).await?;
    reply_ephemeral_and_track(&ctx, FormTable::MallShop, id, format!("✅ Mall shop submitted as **{}**.", FormTable::MallShop.display_id(id))).await?;
    Ok(())
}
