use crate::models::FormTable;
use serenity::builder::CreateEmbed;

use super::{
    add_form_details_fields, attach_screenshots, base_form_embed,
    format_discord_timestamp, palette, parse_screenshot_urls,
};

pub fn build_submission_embed(
    table: FormTable,
    display_id: String,
    submitter: &str,
    data: &serde_json::Value,
) -> CreateEmbed {
    let submitted_at = data
        .get("submitted_at")
        .and_then(|v| v.as_str())
        .map(format_discord_timestamp)
        .unwrap_or_default();

    let mut embed = base_form_embed(
        format!("{} · Pending Review", table.display_label()),
        palette::BLURPLE,
        format!("{display_id}"),
    )
    .field("Submitted by", submitter, true);

    if !submitted_at.is_empty() {
        embed = embed.field("Submitted", submitted_at, true);
    }

    embed = add_form_details_fields(embed, data);
    embed = attach_screenshots(embed, &parse_screenshot_urls(data));
    embed
}
