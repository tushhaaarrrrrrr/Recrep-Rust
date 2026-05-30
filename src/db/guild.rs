use crate::{models::GuildConfigRow, BotError};
use sqlx::PgPool;

pub async fn upsert_guild_config(pool: &PgPool, config: &GuildConfigRow) -> Result<(), BotError> {
    sqlx::query(
        r#"
        INSERT INTO guild_config (
            guild_id, approval_channel_id, recruitment_channel_id, progress_channel_id,
            invoice_channel_id, mall_shop_channel_id, mall_shop_alert_channel_id,
            supplier_channel_id, demolition_channel_id, eviction_channel_id,
            scroll_channel_id, community_guild_id, player_role_id, updated_at
        )
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13, NOW())
        ON CONFLICT (guild_id) DO UPDATE SET
            approval_channel_id = EXCLUDED.approval_channel_id,
            recruitment_channel_id = EXCLUDED.recruitment_channel_id,
            progress_channel_id = EXCLUDED.progress_channel_id,
            invoice_channel_id = EXCLUDED.invoice_channel_id,
            mall_shop_channel_id = EXCLUDED.mall_shop_channel_id,
            mall_shop_alert_channel_id = EXCLUDED.mall_shop_alert_channel_id,
            supplier_channel_id = EXCLUDED.supplier_channel_id,
            demolition_channel_id = EXCLUDED.demolition_channel_id,
            eviction_channel_id = EXCLUDED.eviction_channel_id,
            scroll_channel_id = EXCLUDED.scroll_channel_id,
            community_guild_id = EXCLUDED.community_guild_id,
            player_role_id = EXCLUDED.player_role_id,
            updated_at = NOW()
        "#,
    )
    .bind(config.guild_id)
    .bind(config.approval_channel_id)
    .bind(config.recruitment_channel_id)
    .bind(config.progress_channel_id)
    .bind(config.invoice_channel_id)
    .bind(config.mall_shop_channel_id)
    .bind(config.mall_shop_alert_channel_id)
    .bind(config.supplier_channel_id)
    .bind(config.demolition_channel_id)
    .bind(config.eviction_channel_id)
    .bind(config.scroll_channel_id)
    .bind(config.community_guild_id)
    .bind(config.player_role_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_guild_config(pool: &PgPool, guild_id: u64) -> Result<Option<GuildConfigRow>, BotError> {
    let row = sqlx::query_as::<_, GuildConfigRow>(
        r#"
        SELECT guild_id, approval_channel_id, recruitment_channel_id, progress_channel_id,
               invoice_channel_id, mall_shop_channel_id, mall_shop_alert_channel_id,
               supplier_channel_id, demolition_channel_id, eviction_channel_id,
               scroll_channel_id, community_guild_id, player_role_id
        FROM guild_config WHERE guild_id = $1
        "#,
    )
    .bind(guild_id as i64)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn delete_guild_config(pool: &PgPool, guild_id: u64) -> Result<(), BotError> {
    sqlx::query("DELETE FROM guild_config WHERE guild_id = $1")
        .bind(guild_id as i64)
        .execute(pool)
        .await?;
    Ok(())
}
