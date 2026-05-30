use serenity::builder::{CreateEmbed, CreateEmbedFooter};

use super::palette;

pub fn build_denial_embed(
    form_type: &str,
    form_id: String,
    denied_by: &str,
    reason: Option<&str>,
) -> CreateEmbed {
    let mut embed = CreateEmbed::new()
        .title(format!("{} · Denied", pretty_type(form_type)))
        .color(palette::CRIMSON)
        .footer(CreateEmbedFooter::new(form_id))
        .field("Denied by", denied_by, true);

    let reason_text = reason
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("No reason provided.");
    embed = embed.field("Reason", reason_text, false);
    embed
}

fn pretty_type(raw: &str) -> String {
    raw.split('_')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut chars = p.chars();
            match chars.next() {
                Some(first) => first
                    .to_uppercase()
                    .chain(chars.flat_map(|c| c.to_lowercase()))
                    .collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
