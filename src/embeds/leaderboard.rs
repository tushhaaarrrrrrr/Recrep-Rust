use serenity::builder::{CreateEmbed, CreateEmbedFooter};

use super::palette;

pub fn build_leaderboard_embed(
    title: &str,
    entries: &[(usize, String, i64, String)],
    page: usize,
    total_pages: usize,
    total: usize,
) -> CreateEmbed {
    // Medal emojis for top 3
    let rank_prefix = |rank: usize| match rank {
        1 => "🥇",
        2 => "🥈",
        3 => "🥉",
        _ => "·",
    };

    let desc = entries
        .iter()
        .map(|(rank, name, value, unit)| {
            format!(
                "{} **#{rank}** {name} — **{value}** {unit}",
                rank_prefix(*rank)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    CreateEmbed::new()
        .title(title)
        .color(palette::GOLD)
        .description(desc)
        .footer(CreateEmbedFooter::new(format!(
            "Page {page}/{total_pages} · {total} total"
        )))
}
