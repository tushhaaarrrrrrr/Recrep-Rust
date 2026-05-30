use serenity::builder::{CreateEmbed, CreateEmbedFooter};

use super::palette;

pub fn build_stats_embed(
    member_name: &str,
    period: &str,
    breakdown: &[(String, i64)],
) -> CreateEmbed {
    let mut embed = CreateEmbed::new()
        .title(format!("Stats — {member_name}"))
        .color(palette::STEEL)
        .description(format!("Period: **{period}**"))
        .footer(CreateEmbedFooter::new(
            "Only approved forms count toward reputation",
        ));

    for (k, v) in breakdown {
        embed = embed.field(k, v.to_string(), true);
    }
    embed
}
