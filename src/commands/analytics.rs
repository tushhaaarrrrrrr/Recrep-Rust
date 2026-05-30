use crate::{db::audit, models::FormTable, BotError};
use serenity::builder::{CreateEmbed, CreateEmbedFooter};

/// View community analytics: pending queue, total reputation, and per-table approved counts.
#[poise::command(slash_command)]
pub async fn analytics(ctx: crate::Context<'_>) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 4).await?;

    let pending = crate::db::forms::get_all_pending(&ctx.data().pool)
        .await?
        .len();

    let rep_total: i64 =
        sqlx::query_scalar("SELECT COALESCE(SUM(reputation),0) FROM staff_member")
            .fetch_one(&ctx.data().pool)
            .await?;

    // Union all tables in a single round-trip.
    let approved_counts = sqlx::query_as::<_, (String, i64)>(
        r#"
        SELECT 'recruitment'        AS t, COUNT(*)::BIGINT FROM recruitment        WHERE status = 'approved'
        UNION ALL
        SELECT 'progress_report',          COUNT(*)::BIGINT FROM progress_report   WHERE status = 'approved'
        UNION ALL
        SELECT 'purchase_invoice',         COUNT(*)::BIGINT FROM purchase_invoice  WHERE status = 'approved'
        UNION ALL
        SELECT 'mall_shop',                COUNT(*)::BIGINT FROM mall_shop         WHERE status = 'approved'
        UNION ALL
        SELECT 'supplier',                 COUNT(*)::BIGINT FROM supplier          WHERE status = 'approved'
        UNION ALL
        SELECT 'demolition_report',        COUNT(*)::BIGINT FROM demolition_report WHERE status = 'approved'
        UNION ALL
        SELECT 'demolition_request',       COUNT(*)::BIGINT FROM demolition_request WHERE status = 'approved'
        UNION ALL
        SELECT 'eviction_report',          COUNT(*)::BIGINT FROM eviction_report   WHERE status = 'approved'
        UNION ALL
        SELECT 'scroll_completion',        COUNT(*)::BIGINT FROM scroll_completion  WHERE status = 'approved'
        "#,
    )
    .fetch_all(&ctx.data().pool)
    .await?;

    let total_approved: i64 = approved_counts.iter().map(|(_, c)| c).sum();

    let mut embed = CreateEmbed::new()
        .title("📊 Analytics")
        .color(crate::embeds::palette::STEEL)
        .footer(CreateEmbedFooter::new("Approved counts only — denied/held excluded"))
        .field("Pending Queue", pending.to_string(), true)
        .field("Total Reputation", rep_total.to_string(), true)
        .field("Total Approved", total_approved.to_string(), true);

    // Per-table counts, labelled with display names.
    let count_map: std::collections::HashMap<_, _> = approved_counts.into_iter().collect();
    for table in FormTable::all() {
        let count = count_map
            .get(table.table_name())
            .copied()
            .unwrap_or(0);
        embed = embed.field(table.display_label(), count.to_string(), true);
    }

    let _ = audit::insert_audit_log(
        &ctx.data().pool,
        ctx.author().id.get(),
        "analytics_view",
        Some("analytics"),
        None,
        None,
    )
    .await;

    ctx.send(poise::CreateReply::default().embed(embed)).await?;
    Ok(())
}
