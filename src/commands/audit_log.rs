use crate::{db::audit, BotError};
use serenity::builder::{CreateEmbed, CreateEmbedFooter};

/// View recent system audit events and administrative actions.
#[poise::command(slash_command)]
pub async fn audit_log(
    ctx: crate::Context<'_>,
    #[description = "Number of recent entries to show (max 25, default 10)"]
    limit: Option<i64>,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 5).await?;

    let limit = limit.unwrap_or(10).clamp(1, 25);
    let rows = audit::recent_audit_logs(&ctx.data().pool, limit).await?;

    if rows.is_empty() {
        ctx.say("Audit log is empty.").await?;
        return Ok(());
    }

    let mut embed = CreateEmbed::new()
        .title("🔍 Recent Audit Events")
        .color(crate::embeds::palette::SLATE)
        .footer(CreateEmbedFooter::new(format!("Showing last {limit} entries")));

    for row in &rows {
        let target = match (&row.target_type, &row.target_id) {
            (Some(t), Some(id)) => format!("`{t}:{id}`"),
            (Some(t), None) => format!("`{t}`"),
            _ => "—".into(),
        };
        embed = embed.field(
            format!("#{} — {}", row.id, row.action),
            format!(
                "<@{}> · {} · {}",
                row.actor_id,
                target,
                format!("<t:{}:R>", row.created_at.unix_timestamp()),
            ),
            false,
        );
    }

    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}
