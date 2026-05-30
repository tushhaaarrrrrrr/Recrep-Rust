//! Mall shop payment alert service.
//!
//! Sends due / overdue rent notifications to every guild that has configured
//! a `mall_shop_alert_channel_id`.  The task runs on a configurable interval
//! (default: every 6 hours) and de-duplicates alerts so the same payment
//! window is never re-notified.

use crate::{db::mall_shop, embeds::palette, BotError, Data};
use serenity::builder::{CreateEmbed, CreateMessage};
use serenity::model::id::ChannelId;
use serenity::prelude::Context;
use time::OffsetDateTime;
use tracing::info;

const OVERDUE_GRACE_DAYS: i64 = 3;

pub async fn run_once(ctx: &Context, data: &Data) -> Result<(), BotError> {
    let alerts = mall_shop::get_due_alerts(&data.pool).await?;
    if alerts.is_empty() {
        return Ok(());
    }

    // Fetch all configured alert channels in one query.
    let guilds: Vec<(i64, i64)> = sqlx::query_as::<_, (i64, i64)>(
        "SELECT guild_id, mall_shop_alert_channel_id \
         FROM guild_config \
         WHERE mall_shop_alert_channel_id IS NOT NULL",
    )
    .fetch_all(&data.pool)
    .await?;

    if guilds.is_empty() {
        return Ok(());
    }

    for (form_id, owner, shops, due, amount) in alerts {
        let Some(due_date) = due else {
            continue;
        };

        let today = OffsetDateTime::now_utc().date();
        let overdue_days = (today - due_date).whole_days();
        let overdue = overdue_days > OVERDUE_GRACE_DAYS;

        let embed = build_alert_embed(&owner, shops, &amount, &due_date.to_string(), overdue, overdue_days);
        let mut sent_any = false;

        for (_, channel_id) in &guilds {
            let result = ChannelId::new(*channel_id as u64)
                .send_message(ctx.http.clone(), CreateMessage::new().embed(embed.clone()))
                .await;
            if result.is_ok() {
                sent_any = true;
            } else {
                tracing::warn!(
                    channel_id,
                    form_id,
                    "mall shop alert delivery failed for channel"
                );
            }
        }

        if sent_any {
            mall_shop::mark_alert_sent(&data.pool, form_id, overdue, due_date).await?;
            info!(
                form_id,
                owner = %owner,
                overdue,
                overdue_days,
                "mall shop alert sent"
            );
        }
    }

    Ok(())
}

fn build_alert_embed(
    owner: &str,
    shops: i64,
    amount: &str,
    due_date: &str,
    overdue: bool,
    overdue_days: i64,
) -> CreateEmbed {
    let (icon, title, color) = if overdue {
        ("⚠️", "Rent Overdue", palette::CRIMSON)
    } else {
        ("🔔", "Rent Due Soon", palette::AMBER)
    };

    let mut embed = CreateEmbed::new()
        .title(format!("{icon} {title}"))
        .color(color)
        .field("Owner",    owner,            true)
        .field("Shops",    shops.to_string(), true)
        .field("Amount",   amount,            true)
        .field("Due Date", due_date,          true);

    if overdue {
        embed = embed.field("Days Overdue", overdue_days.to_string(), true);
    }

    embed
}
