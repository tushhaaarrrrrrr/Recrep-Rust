use crate::{db::lookup, embeds::palette, BotError};
use serenity::builder::{CreateEmbed, CreateEmbedFooter};
use std::collections::BTreeMap;

const MAX_HITS: usize = 20;

fn hit_embed(title: &str, query: &str, hits: Vec<lookup::LookupHit>) -> CreateEmbed {
    let mut embed = CreateEmbed::new()
        .title(title)
        .color(palette::STEEL)
        .footer(CreateEmbedFooter::new(format!("Query: {query}")));

    if hits.is_empty() {
        return embed.description("No matching forms found.");
    }

    for hit in hits.iter().take(MAX_HITS) {
        let ts = format!("<t:{}:R>", hit.submitted_at.unix_timestamp());
        embed = embed.field(
            hit.table.display_id(hit.form_id),
            format!("{} · {} · `{}`", hit.table.display_label(), ts, hit.status),
            false,
        );
    }

    if hits.len() > MAX_HITS {
        embed = embed.description(format!(
            "Showing {MAX_HITS} of {} results. Refine your query for more specific results.",
            hits.len()
        ));
    }

    embed
}

/// Search across all form types for a player by their in-game username.
#[poise::command(slash_command)]
pub async fn lookup_player(
    ctx: crate::Context<'_>,
    ingame_username: String,
) -> Result<(), BotError> {
    ctx.defer().await?;
    let hits = lookup::lookup_by_player(&ctx.data().pool, &ingame_username).await?;

    if hits.is_empty() {
        ctx.say(format!("No forms found for `{ingame_username}`."))
            .await?;
        return Ok(());
    }

    // Summary by table
    let mut by_table: BTreeMap<&'static str, (usize, String, i64)> = BTreeMap::new();
    for hit in &hits {
        let entry = by_table
            .entry(hit.table.display_label())
            .or_insert((0, hit.status.clone(), hit.submitted_at.unix_timestamp()));
        entry.0 += 1;
        if hit.submitted_at.unix_timestamp() > entry.2 {
            entry.2 = hit.submitted_at.unix_timestamp();
            entry.1 = hit.status.clone();
        }
    }

    let summary = by_table
        .iter()
        .map(|(table, (count, last_status, last_ts))| {
            format!(
                "**{table}** — {count} · latest <t:{last_ts}:R> · `{last_status}`"
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    let mut embed = CreateEmbed::new()
        .title(format!("🔍 Player Lookup: {ingame_username}"))
        .color(palette::STEEL)
        .description(summary)
        .footer(CreateEmbedFooter::new(format!(
            "{} total matches",
            hits.len()
        )));

    for hit in hits.iter().take(MAX_HITS) {
        let ts = format!("<t:{}:R>", hit.submitted_at.unix_timestamp());
        embed = embed.field(
            hit.table.display_id(hit.form_id),
            format!("{} · {} · `{}`", hit.table.display_label(), ts, hit.status),
            false,
        );
    }

    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}

/// Search for recruitment applications by player username.
#[poise::command(slash_command)]
pub async fn lookup_recruitment(
    ctx: crate::Context<'_>,
    query: String,
) -> Result<(), BotError> {
    ctx.defer().await?;
    let hits = lookup::lookup_recruitment(&ctx.data().pool, &query).await?;
    let embed = hit_embed("🔍 Recruitment Search", &query, hits);
    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}

/// Search for purchase invoices by buyer in-game name.
#[poise::command(slash_command)]
pub async fn lookup_invoice(
    ctx: crate::Context<'_>,
    buyer_ingame: String,
) -> Result<(), BotError> {
    ctx.defer().await?;
    let hits = lookup::lookup_invoice(&ctx.data().pool, &buyer_ingame).await?;
    let embed = hit_embed("🔍 Invoice Search", &buyer_ingame, hits);
    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}

/// Search for mall shop registrations by owner username.
#[poise::command(slash_command)]
pub async fn lookup_mall_shop(
    ctx: crate::Context<'_>,
    query: String,
) -> Result<(), BotError> {
    ctx.defer().await?;
    let hits = lookup::lookup_mall_shop(&ctx.data().pool, &query).await?;
    let embed = hit_embed("🔍 Mall Shop Search", &query, hits);
    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}
