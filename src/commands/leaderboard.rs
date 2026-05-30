use crate::{db::reputation, embeds::leaderboard::build_leaderboard_embed, BotError};
use std::time::Duration;

/// View community rankings by reputation category and time period.
///
/// Valid categories: `reputation`, `recruitment`, `progress_report`, etc.
/// Valid periods: `weekly`, `biweekly`, `monthly`, `all`
#[poise::command(slash_command)]
pub async fn leaderboard(
    ctx: crate::Context<'_>,
    #[description = "Category (e.g. reputation, recruitment)"]
    category: String,
    #[description = "Period: weekly | biweekly | monthly | all"]
    period: String,
    page: Option<usize>,
) -> Result<(), BotError> {
    ctx.defer().await?;

    let cache_key = format!("leaderboard:{category}:{period}");
    let rows = if let Some(cached) = ctx.data().cache.get_leaderboard(&cache_key) {
        cached
    } else {
        let rows = reputation::get_leaderboard(&ctx.data().pool, &category, &period).await?;
        ctx.data().cache.set_leaderboard(
            &cache_key,
            rows.clone(),
            Duration::from_secs(ctx.data().config.stat_cache_ttl_secs),
        );
        rows
    };

    if rows.is_empty() {
        ctx.say("No data found for that category / period combination.")
            .await?;
        return Ok(());
    }

    let per_page = 10usize;
    let total_pages = rows.len().max(1).div_ceil(per_page);
    let page = page.unwrap_or(1).clamp(1, total_pages);
    let start = (page - 1).saturating_mul(per_page);
    let end = (start + per_page).min(rows.len());

    let entries: Vec<(usize, String, i64, String)> = rows[start..end]
        .iter()
        .enumerate()
        .map(|(i, row)| (start + i + 1, row.name.clone(), row.points, "pts".into()))
        .collect();

    let title = format!(
        "{} {} Leaderboard",
        period_label(&period),
        category_label(&category)
    );

    let embed = build_leaderboard_embed(&title, &entries, page, total_pages, rows.len());
    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}

fn period_label(period: &str) -> &str {
    match period {
        "weekly"   => "Weekly",
        "biweekly" => "Biweekly",
        "monthly"  => "Monthly",
        "all"      => "All-Time",
        other      => other,
    }
}

fn category_label(cat: &str) -> String {
    cat.split('_')
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(f) => f.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
