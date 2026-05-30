use crate::models::FormTable;
use serenity::builder::CreateEmbed;

use super::{
    add_form_details_fields, attach_screenshots, base_form_embed, palette,
    parse_screenshot_urls,
};

pub fn build_approval_embed(
    table: FormTable,
    display_id: String,
    approver: &str,
    data: &serde_json::Value,
) -> CreateEmbed {
    let mut embed = base_form_embed(
        format!("{} · Approved ✅", table.display_label()),
        palette::MINT,
        format!("{display_id} · approved by {approver}"),
    );

    // Show the submitter with mention if the ID is available.
    if let Some(submitter) = data.get("submitter_display").and_then(|v| v.as_str()) {
        let label = match data.get("submitted_by").and_then(|v| v.as_i64()) {
            Some(id) => format!("{submitter} (<@{id}>)"),
            None => submitter.to_string(),
        };
        embed = embed.field("Player", label, true);
    }

    embed = embed.field("Approved by", approver, true);
    embed = add_form_details_fields(embed, data);
    embed = attach_screenshots(embed, &parse_screenshot_urls(data));
    embed
}
