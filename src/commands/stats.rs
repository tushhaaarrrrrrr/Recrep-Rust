use crate::{db::reputation, embeds::stats::build_stats_embed, BotError};
use serenity::all::Member;

/// Display personal or member reputation statistics and form submission counts for a given period.
///
/// Valid periods: `weekly`, `biweekly`, `monthly`, `all`
#[poise::command(slash_command)]
pub async fn stats(
    ctx: crate::Context<'_>,
    member: Option<Member>,
    #[description = "Period: weekly | biweekly | monthly | all"]
    period: String,
) -> Result<(), BotError> {
    ctx.defer().await?;

    let target = member
        .as_ref()
        .map(|m| m.user.id.get())
        .unwrap_or_else(|| ctx.author().id.get());

    // Only elevated staff may view other members' stats.
    if target != ctx.author().id.get() {
        crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 4).await?;
    }

    let stats = reputation::get_user_stats(&ctx.data().pool, target, &period).await?;

    let name = member
        .as_ref()
        .map(|m| m.user.name.as_str())
        .unwrap_or(&ctx.author().name);

    // Sort deterministically: reputation last for visual emphasis.
    let mut items: Vec<_> = stats.counts.into_iter().collect();
    items.sort_unstable_by(|a, b| {
        let a_rep = a.0 == "reputation";
        let b_rep = b.0 == "reputation";
        match (a_rep, b_rep) {
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ => a.0.cmp(&b.0),
        }
    });

    let embed = build_stats_embed(name, &period, &items);
    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}
