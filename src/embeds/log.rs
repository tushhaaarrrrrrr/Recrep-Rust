use crate::models::FormTable;
use serenity::builder::CreateEmbed;

use super::{
    add_form_details_fields, attach_screenshots, base_form_embed,
    format_discord_timestamp, palette, parse_screenshot_urls,
};

fn action_meta(action: &str) -> (&'static str, u32) {
    match action {
        "submitted" | "resubmitted" => ("📥 Submitted",  palette::BLURPLE),
        "approved"                  => ("✅ Approved",   palette::MINT),
        "denied"                    => ("❌ Denied",     palette::CRIMSON),
        "held"                      => ("⏸️ Held",      palette::AMBER),
        _                           => ("📋 Updated",   palette::SLATE),
    }
}

fn submitted_by_label(data: &serde_json::Value) -> Option<String> {
    let obj = data.as_object()?;
    let name = obj.get("submitter_display").and_then(|v| v.as_str())?;
    let id = obj.get("submitted_by").and_then(|v| v.as_i64());
    Some(match id {
        Some(id) => format!("{name} (<@{id}>)"),
        None     => name.to_string(),
    })
}

pub fn build_form_log_embed(
    table: FormTable,
    display_id: String,
    action: &str,
    actor: &str,
    data: &serde_json::Value,
    note: Option<&str>,
) -> CreateEmbed {
    let (action_label, color) = action_meta(action);

    let mut embed = base_form_embed(
        format!("{} · {}", table.display_label(), action_label),
        color,
        display_id.clone(),
    );

    if let Some(submitted_by) = submitted_by_label(data) {
        embed = embed.field("Player", submitted_by, true);
    }
    embed = embed.field("By", actor, true);

    if let Some(submitted_at) = data.get("submitted_at").and_then(|v| v.as_str()) {
        embed = embed.field("Submitted", format_discord_timestamp(submitted_at), true);
    }

    if let Some(note) = note.filter(|s| !s.trim().is_empty()) {
        let label = match action {
            "denied" => "Reason",
            _ => "Note",
        };
        embed = embed.field(label, note, false);
    }

    embed = add_form_details_fields(embed, data);
    embed = attach_screenshots(embed, &parse_screenshot_urls(data));
    embed
}
