use crate::{db::lookup, embeds::palette, BotError};
use serenity::builder::{CreateEmbed, CreateEmbedFooter};

const MAX_HITS: usize = 20;

/// Review the complete form submission history for a player (staff use only).
#[poise::command(slash_command)]
pub async fn form_history(
    ctx: crate::Context<'_>,
    #[description = "Player username or Discord ID to look up"]
    query: String,
) -> Result<(), BotError> {
    ctx.defer().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 4).await?;

    let hits = lookup::lookup_by_player(&ctx.data().pool, &query).await?;

    if hits.is_empty() {
        ctx.say(format!("No form history found for `{query}`."))
            .await?;
        return Ok(());
    }

    let mut embed = CreateEmbed::new()
        .title(format!("📜 Form History — {query}"))
        .color(palette::STEEL)
        .footer(CreateEmbedFooter::new(format!(
            "{} total records · showing first {MAX_HITS}",
            hits.len()
        )));

    for hit in hits.iter().take(MAX_HITS) {
        embed = embed.field(
            hit.table.display_id(hit.form_id),
            format!(
                "{} · <t:{}:R> · `{}`",
                hit.table.display_label(),
                hit.submitted_at.unix_timestamp(),
                hit.status
            ),
            false,
        );
    }

    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}
