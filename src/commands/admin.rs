use crate::{
    db::{audit, guild, reputation, roles as db_roles, staff},
    models::{GuildConfigRow, StaffRole},
    services::role_service,
    validation::choices::{LogChannelTarget, RoleAction, StaffRoleChoice},
    BotError,
};
use serde_json::Value;
use serenity::all::{ChannelId, Member};
use std::fs;

fn empty_config(guild_id: i64) -> GuildConfigRow {
    GuildConfigRow {
        guild_id,
        approval_channel_id: None,
        recruitment_channel_id: None,
        progress_channel_id: None,
        invoice_channel_id: None,
        mall_shop_channel_id: None,
        mall_shop_alert_channel_id: None,
        supplier_channel_id: None,
        demolition_channel_id: None,
        eviction_channel_id: None,
        scroll_channel_id: None,
        community_guild_id: None,
        player_role_id: None,
    }
}

async fn load_config(ctx: &crate::Context<'_>) -> Result<(u64, GuildConfigRow), BotError> {
    let guild_id = ctx.guild_id().ok_or_else(|| BotError::Config("this command must be used in a guild".into()))?;
    let config = guild::get_guild_config(&ctx.data().pool, guild_id.get())
        .await?
        .unwrap_or_else(|| empty_config(guild_id.get() as i64));
    Ok((guild_id.get(), config))
}

fn role_permission(role: &StaffRole) -> u8 {
    role.permission_level()
}

async fn finish_config_change(ctx: &crate::Context<'_>, guild_id: u64, action: &str, details: Option<Value>) -> Result<(), BotError> {
    ctx.data().cache.invalidate_guild_config(guild_id);
    let actor = ctx.author().id.get();
    let _ = audit::insert_audit_log(&ctx.data().pool, actor, action, Some("guild_config"), Some(&guild_id.to_string()), details).await;
    Ok(())
}

async fn form_status_counts(pool: &sqlx::PgPool) -> Result<Vec<(String, i64)>, BotError> {
    let tables = [
        crate::models::FormTable::Recruitment,
        crate::models::FormTable::ProgressReport,
        crate::models::FormTable::PurchaseInvoice,
        crate::models::FormTable::MallShop,
        crate::models::FormTable::Supplier,
        crate::models::FormTable::DemolitionReport,
        crate::models::FormTable::DemolitionRequest,
        crate::models::FormTable::EvictionReport,
        crate::models::FormTable::ScrollCompletion,
    ];
    let mut out = Vec::new();
    for table in tables {
        let sql = format!(
            "SELECT status, COUNT(*)::BIGINT FROM {} GROUP BY status ORDER BY status",
            table.table_name()
        );
        let rows = sqlx::query_as::<_, (String, i64)>(&sql).fetch_all(pool).await?;
        for (status, count) in rows {
            out.push((format!("{}:{}", table.table_name(), status), count));
        }
    }
    Ok(out)
}

fn memory_status_kb() -> Option<String> {
    let data = fs::read_to_string("/proc/self/status").ok()?;
    for line in data.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return Some(rest.trim().to_string());
        }
    }
    None
}


/// Configure the channel where form approvals are posted and monthly archives are created.
#[poise::command(slash_command)]
pub async fn set_approval_channel(ctx: crate::Context<'_>, channel: ChannelId) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    let (guild_id, mut config) = load_config(&ctx).await?;
    config.guild_id = guild_id as i64;
    config.approval_channel_id = Some(channel.get() as i64);
    guild::upsert_guild_config(&ctx.data().pool, &config).await?;
    finish_config_change(&ctx, guild_id, "set_approval_channel", Some(Value::from(channel.get() as i64))).await?;
    ctx.say("✅ Approval channel updated.").await?;
    Ok(())
}

/// Designate submission channels for specific form types to organize community contributions.
#[poise::command(slash_command)]
pub async fn set_log_channel(ctx: crate::Context<'_>, log_type: LogChannelTarget, channel: ChannelId) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    let (guild_id, mut config) = load_config(&ctx).await?;
    config.guild_id = guild_id as i64;
    match log_type {
        LogChannelTarget::Recruitment => config.recruitment_channel_id = Some(channel.get() as i64),
        LogChannelTarget::ProgressReport => config.progress_channel_id = Some(channel.get() as i64),
        LogChannelTarget::PurchaseInvoice => config.invoice_channel_id = Some(channel.get() as i64),
        LogChannelTarget::MallShop => config.mall_shop_channel_id = Some(channel.get() as i64),
        LogChannelTarget::Supplier => config.supplier_channel_id = Some(channel.get() as i64),
        LogChannelTarget::DemolitionReport | LogChannelTarget::DemolitionRequest => config.demolition_channel_id = Some(channel.get() as i64),
        LogChannelTarget::EvictionReport => config.eviction_channel_id = Some(channel.get() as i64),
        LogChannelTarget::ScrollCompletion => config.scroll_channel_id = Some(channel.get() as i64),
    }
    guild::upsert_guild_config(&ctx.data().pool, &config).await?;
    finish_config_change(&ctx, guild_id, "set_log_channel", Some(Value::from(log_type.as_str()))).await?;
    ctx.say(format!("✅ {} channel updated.", log_type.as_str())).await?;
    Ok(())
}

/// Set the Discord server ID for player role assignment and community integration.
#[poise::command(slash_command)]
pub async fn set_community_guild(ctx: crate::Context<'_>, guild_id: String) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    let parsed = guild_id.parse::<i64>().map_err(|_| BotError::ParseError("invalid guild id".into()))?;
    let (stored_guild_id, mut config) = load_config(&ctx).await?;
    config.guild_id = stored_guild_id as i64;
    config.community_guild_id = Some(parsed);
    guild::upsert_guild_config(&ctx.data().pool, &config).await?;
    finish_config_change(&ctx, stored_guild_id, "set_community_guild", Some(Value::from(parsed))).await?;
    ctx.say("✅ Community guild updated.").await?;
    Ok(())
}

/// Configure the role assigned to players upon recruitment approval.
#[poise::command(slash_command)]
pub async fn set_player_role(ctx: crate::Context<'_>, role_id: String) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    let parsed = role_id.parse::<i64>().map_err(|_| BotError::ParseError("invalid role id".into()))?;
    let (stored_guild_id, mut config) = load_config(&ctx).await?;
    config.guild_id = stored_guild_id as i64;
    config.player_role_id = Some(parsed);
    guild::upsert_guild_config(&ctx.data().pool, &config).await?;
    finish_config_change(&ctx, stored_guild_id, "set_player_role", Some(Value::from(parsed))).await?;
    ctx.say("✅ Player role updated.").await?;
    Ok(())
}

/// Configure the channel for mall shop payment notifications and alerts.
#[poise::command(slash_command)]
pub async fn set_mall_shop_alert_channel(ctx: crate::Context<'_>, channel: ChannelId) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    let (guild_id, mut config) = load_config(&ctx).await?;
    config.guild_id = guild_id as i64;
    config.mall_shop_alert_channel_id = Some(channel.get() as i64);
    guild::upsert_guild_config(&ctx.data().pool, &config).await?;
    finish_config_change(&ctx, guild_id, "set_mall_shop_alert_channel", Some(Value::from(channel.get() as i64))).await?;
    ctx.say("✅ Mall shop alert channel updated.").await?;
    Ok(())
}

/// Manage staff member permissions and roles (list, grant, or revoke).
#[poise::command(slash_command)]
pub async fn role(
    ctx: crate::Context<'_>,
    action: RoleAction,
    member: Option<Member>,
    role: Option<StaffRoleChoice>,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;

    // Permission gate — list requires level 2, grant/revoke require level 5.
    let needed_level = match action {
        RoleAction::List => 2,
        RoleAction::Grant | RoleAction::Revoke => 5,
    };
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), needed_level).await?;

    match action {
        RoleAction::List => {
            let target = member.as_ref().map(|m| m.user.id.get()).unwrap_or_else(|| ctx.author().id.get());
            let roles = role_service::get_all_roles(&ctx.data().pool, target).await?;
            let text = if roles.is_empty() {
                format!("<@{target}> has no roles.")
            } else {
                let names: Vec<&str> = roles.iter().map(|r| r.role_name()).collect();
                format!("<@{target}> roles: {}", names.join(", "))
            };
            ctx.say(text).await?;
        }
        RoleAction::Grant => {
            let member = member.ok_or_else(|| BotError::InvalidField("A member is required for grant.".into()))?;
            let choice = role.ok_or_else(|| BotError::InvalidField("A role is required for grant.".into()))?;
            let staff_role = StaffRole::from_str(choice.role_name())
                .ok_or_else(|| BotError::InvalidField(choice.role_name().into()))?;
            let actor_level = role_service::permission_level(&ctx.data().pool, ctx.author().id.get()).await?;
            if ctx.author().id.get() != ctx.data().config.owner_id && actor_level <= role_permission(&staff_role) {
                return Err(BotError::Unauthorized);
            }
            staff::upsert_staff_member(&ctx.data().pool, member.user.id.get(), Some(&member.user.name)).await?;
            db_roles::grant_role(&ctx.data().pool, member.user.id.get(), staff_role.role_name(), Some(ctx.author().id.get())).await?;
            if staff_role.is_authority() { role_service::sync_co_mayor(&ctx.data().pool, member.user.id.get()).await?; }
            ctx.data().cache.invalidate_user_roles(member.user.id.get());
            let _ = audit::insert_audit_log(
                &ctx.data().pool,
                ctx.author().id.get(),
                "role_grant",
                Some("user_roles"),
                Some(&member.user.id.get().to_string()),
                Some(serde_json::json!({"role": staff_role.role_name()})),
            ).await;
            ctx.say(format!("✅ Granted `{}` to {}.", staff_role.role_name(), member.user.name)).await?;
        }
        RoleAction::Revoke => {
            let member = member.ok_or_else(|| BotError::InvalidField("A member is required for revoke.".into()))?;
            let choice = role.ok_or_else(|| BotError::InvalidField("A role is required for revoke.".into()))?;
            let staff_role = StaffRole::from_str(choice.role_name())
                .ok_or_else(|| BotError::InvalidField(choice.role_name().into()))?;
            let actor_level = role_service::permission_level(&ctx.data().pool, ctx.author().id.get()).await?;
            if ctx.author().id.get() != ctx.data().config.owner_id && actor_level <= role_permission(&staff_role) {
                return Err(BotError::Unauthorized);
            }
            db_roles::revoke_role(&ctx.data().pool, member.user.id.get(), staff_role.role_name()).await?;
            if staff_role.is_authority() { role_service::sync_co_mayor(&ctx.data().pool, member.user.id.get()).await?; }
            ctx.data().cache.invalidate_user_roles(member.user.id.get());
            let _ = audit::insert_audit_log(
                &ctx.data().pool,
                ctx.author().id.get(),
                "role_revoke",
                Some("user_roles"),
                Some(&member.user.id.get().to_string()),
                Some(serde_json::json!({"role": staff_role.role_name()})),
            ).await;
            ctx.say(format!("❌ Revoked `{}` from {}.", staff_role.role_name(), member.user.name)).await?;
        }
    }
    Ok(())
}


/// Display all guild configuration settings and staff role distribution.
#[poise::command(slash_command)]
pub async fn view_config(ctx: crate::Context<'_>) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 5).await?;
    let (guild_id, config) = load_config(&ctx).await?;
    let ch = |v: Option<i64>| v.map(|n| format!("<#{n}>")).unwrap_or_else(|| "`unset`".into());
    let id = |v: Option<i64>| v.map(|n| n.to_string()).unwrap_or_else(|| "`unset`".into());

    let role_rows = sqlx::query_as::<_, (String, i64)>(
        "SELECT role, COUNT(*)::BIGINT FROM user_roles GROUP BY role ORDER BY role",
    )
    .fetch_all(&ctx.data().pool)
    .await?;
    let role_text = if role_rows.is_empty() {
        "None".into()
    } else {
        role_rows.iter().map(|(r, c)| format!("`{r}`: {c}")).collect::<Vec<_>>().join("  ·  ")
    };

    let embed = serenity::builder::CreateEmbed::new()
        .title(format!("⚙️ Guild Config — {guild_id}"))
        .color(crate::embeds::palette::SLATE)
        .field("Approval Channel",    ch(config.approval_channel_id),       true)
        .field("Recruitment",         ch(config.recruitment_channel_id),    true)
        .field("Progress Reports",    ch(config.progress_channel_id),       true)
        .field("Invoices",            ch(config.invoice_channel_id),        true)
        .field("Mall Shop",           ch(config.mall_shop_channel_id),      true)
        .field("Mall Alerts",         ch(config.mall_shop_alert_channel_id), true)
        .field("Supplier",            ch(config.supplier_channel_id),       true)
        .field("Demolition",          ch(config.demolition_channel_id),     true)
        .field("Eviction",            ch(config.eviction_channel_id),       true)
        .field("Scroll",              ch(config.scroll_channel_id),         true)
        .field("Community Guild",     id(config.community_guild_id),        true)
        .field("Player Role",         id(config.player_role_id),            true)
        .field("Role Distribution", role_text, false);
    ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true)).await?;
    Ok(())
}

/// Monitor system health, performance metrics, uptime, and background task status.
#[poise::command(slash_command)]
pub async fn status(ctx: crate::Context<'_>) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 5).await?;
    let pool_state = sqlx::query_scalar::<_, i64>("SELECT 1")
        .fetch_one(&ctx.data().pool)
        .await
        .is_ok();
    let pending = crate::db::forms::get_all_pending(&ctx.data().pool).await?.len();
    let (guild_cfg, _user_roles, _leaderboards, _form_counts, hits, misses) = ctx.data().cache.stats();
    let statuses = form_status_counts(&ctx.data().pool).await?;
    let uptime = crate::START_TIME.elapsed();
    let ping = ctx.ping().await;
    let guild_count = ctx.cache().guild_count();
    let memory = memory_status_kb().unwrap_or_else(|| "unavailable".into());
    let task_health = ["db_keepalive", "stat_cache_refresh", "mall_alerts"]
        .into_iter()
        .map(|task| {
            let value = ctx
                .data()
                .cache
                .task_last_run_age(task)
                .map(|d| format!("last run {}s ago", d.as_secs()))
                .unwrap_or_else(|| "never ran".into());
            format!("{task}: {value}")
        })
        .collect::<Vec<_>>();
    let db_status = if pool_state { "✅ Healthy" } else { "⚠️ Degraded" };
    let task_text = task_health.join("\n");
    let status_text = statuses
        .iter()
        .map(|(k, v)| format!("`{k}`: {v}"))
        .collect::<Vec<_>>()
        .join("  ·  ");

    let embed = serenity::builder::CreateEmbed::new()
        .title("🤖 Bot Status")
        .color(if pool_state { crate::embeds::palette::MINT } else { crate::embeds::palette::CRIMSON })
        .field("Uptime",        format!("`{uptime:?}`"),                           true)
        .field("Latency",       format!("`{ping:?}`"),                             true)
        .field("Database",      db_status,                                          true)
        .field("Guilds (cache)", guild_cfg.to_string(),                            true)
        .field("Guilds (seen)", guild_count.to_string(),                            true)
        .field("Pending",       pending.to_string(),                               true)
        .field("Cache hits",    hits.to_string(),                                   true)
        .field("Cache misses",  misses.to_string(),                                 true)
        .field("Memory RSS",    memory,                                             true)
        .field("Task Health",   format!("```\n{task_text}\n```"),                  false)
        .field("Form Counts",   status_text,                                        false);

    ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true)).await?;
    Ok(())
}

/// Rebuild staff reputation totals by aggregating reputation logs.
#[poise::command(slash_command)]
pub async fn recalculate_reputation(ctx: crate::Context<'_>) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 4).await?;
    reputation::refresh_all_reputation(&ctx.data().pool).await?;
    let _ = audit::insert_audit_log(&ctx.data().pool, ctx.author().id.get(), "recalculate_reputation", Some("reputation_log"), None, None).await;
    ctx.say("✅ Reputation totals recalculated.").await?;
    Ok(())
}

/// Recalculate all staff reputation from approved form history.
#[poise::command(slash_command)]
pub async fn refresh_stats(ctx: crate::Context<'_>) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 5).await?;
    reputation::rebuild_reputation_history(&ctx.data().pool).await?;
    let _ = audit::insert_audit_log(&ctx.data().pool, ctx.author().id.get(), "refresh_stats", Some("reputation_log"), None, None).await;
    ctx.say("✅ Stats rebuilt from approved form history.").await?;
    Ok(())
}

/// Set configuration values for reputation bonus adjustments and special cases.
#[poise::command(slash_command)]
pub async fn set_bonus(ctx: crate::Context<'_>, key: String, value: String) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 5).await?;
    let parsed: Value = serde_json::from_str(&value).map_err(|e| BotError::ParseError(format!("invalid JSON value: {e}")))?;
    let guild_id = ctx.guild_id().ok_or_else(|| BotError::Config("this command must be used in a guild".into()))?;
    sqlx::query(
        r#"
        INSERT INTO bonus_config (guild_id, key, value_json, updated_by, updated_at)
        VALUES ($1, $2, $3, $4, NOW())
        ON CONFLICT (guild_id, key) DO UPDATE SET
            value_json = EXCLUDED.value_json,
            updated_by = EXCLUDED.updated_by,
            updated_at = NOW()
        "#,
    )
    .bind(guild_id.get() as i64)
    .bind(&key)
    .bind(parsed.clone())
    .bind(ctx.author().id.get() as i64)
    .execute(&ctx.data().pool)
    .await?;
    let _ = audit::insert_audit_log(
        &ctx.data().pool,
        ctx.author().id.get(),
        "set_bonus",
        Some("bonus_config"),
        Some(&key),
        Some(serde_json::json!({"value": parsed})),
    ).await;
    ctx.say(format!("✅ Bonus key `{key}` updated.")).await?;
    Ok(())
}

/// Initiate graceful bot shutdown with audit logging.
#[poise::command(slash_command)]
pub async fn shutdown(ctx: crate::Context<'_>) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 6).await?;
    ctx.say("⚠️ Shutting down…").await?;
    ctx.framework().shard_manager().shutdown_all().await;
    Ok(())
}
