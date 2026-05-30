use crate::{commands::common::{map_from_pairs, reply_ephemeral_and_track, submit_form, upload_screenshot_urls}, models::FormTable, validation::choices::PurchaseType, BotError};
use poise::serenity_prelude::Attachment;
use serde_json::Value;

/// Submit a purchase invoice for community transactions and financial record keeping.
#[poise::command(slash_command)]
pub async fn invoice(
    ctx: crate::Context<'_>,
    buyer_nickname: String,
    buyer_ingame: String,
    purchase_type: PurchaseType,
    amount_deposited: f64,
    num_plots: Option<i64>,
    total_plots: Option<i64>,
    banner_color: Option<String>,
    shop_number: Option<String>,
    house_number: Option<i64>,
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
        ("buyer_nickname", Value::from(buyer_nickname)),
        ("buyer_ingame", Value::from(buyer_ingame)),
        ("purchase_type", Value::from(purchase_type.as_str())),
        ("amount_deposited", Value::from(amount_deposited)),
        ("num_plots", Value::from(num_plots.unwrap_or_default())),
        ("total_plots", Value::from(total_plots.unwrap_or_default())),
        ("banner_color", Value::from(banner_color.unwrap_or_default())),
        ("shop_number", Value::from(shop_number.unwrap_or_default())),
        ("house_number", Value::from(house_number.unwrap_or_default())),
    ]);
    let id = submit_form(&ctx, FormTable::PurchaseInvoice, fields, screenshots).await?;
    reply_ephemeral_and_track(&ctx, FormTable::PurchaseInvoice, id, format!("✅ Invoice submitted as **{}**.", FormTable::PurchaseInvoice.display_id(id))).await?;
    Ok(())
}
