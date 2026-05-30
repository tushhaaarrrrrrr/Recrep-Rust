use crate::{
    cache::AppCache,
    db::reputation as db_rep,
    models::points::{REP_POINTS, SCROLL_POINTS},
    BotError,
};
use serde_json::Value;
use sqlx::PgPool;

async fn bonus_points_override(pool: &PgPool, guild_id: u64, key: &str) -> Result<Option<i32>, BotError> {
    let row: Option<Value> = sqlx::query_scalar(
        "SELECT value_json FROM bonus_config WHERE guild_id = $1 AND key = $2",
    )
    .bind(guild_id as i64)
    .bind(key)
    .fetch_optional(pool)
    .await?;

    let Some(value) = row else { return Ok(None); };
    let points = match value {
        Value::Number(n) => n.as_i64().map(|v| v as i32),
        Value::String(s) => s.parse::<i32>().ok(),
        Value::Object(map) => map
            .get("points")
            .and_then(|v| v.as_i64())
            .or_else(|| map.get("amount").and_then(|v| v.as_i64()))
            .map(|v| v as i32),
        _ => None,
    };
    Ok(points)
}

pub async fn award_submitter(
    pool: &PgPool,
    _cache: &AppCache,
    submitter_id: u64,
    form_type: &str,
    form_id: i64,
    scroll_type: Option<&str>,
    guild_id: u64,
) -> Result<(), BotError> {
    let points = if form_type == "scroll_completion" {
        let key = scroll_type.unwrap_or("common");
        if let Some(points) = bonus_points_override(pool, guild_id, &format!("scroll_completion:{key}")).await? {
            points
        } else if let Some(points) = bonus_points_override(pool, guild_id, "scroll_completion").await? {
            points
        } else {
            *SCROLL_POINTS.get(key).unwrap_or(&0)
        }
    } else if let Some(points) = bonus_points_override(pool, guild_id, form_type).await? {
        points
    } else {
        *REP_POINTS.get(form_type).unwrap_or(&0)
    };
    if points > 0 {
        db_rep::add_reputation(pool, submitter_id, points, &format!("Submitted {form_type}"), form_type, Some(form_id)).await?;
    }
    Ok(())
}

pub async fn award_helpers(pool: &PgPool, helper_ids: &[u64], form_id: i64, guild_id: u64) -> Result<(), BotError> {
    let points = bonus_points_override(pool, guild_id, "progress_help").await?.unwrap_or_else(|| *REP_POINTS.get("progress_help").unwrap_or(&0));
    for helper_id in helper_ids {
        db_rep::add_reputation(pool, *helper_id, points, "Helped in progress report", "progress_help", Some(form_id)).await?;
    }
    Ok(())
}

pub async fn award_approver(
    pool: &PgPool,
    _cache: &AppCache,
    approver_id: u64,
    form_type: &str,
    form_id: i64,
    guild_id: u64,
) -> Result<(), BotError> {
    let points = bonus_points_override(pool, guild_id, "approval").await?.unwrap_or_else(|| *REP_POINTS.get("approval").unwrap_or(&0));
    db_rep::add_reputation(pool, approver_id, points, &format!("Approved {form_type}"), "approval", Some(form_id)).await?;
    Ok(())
}
