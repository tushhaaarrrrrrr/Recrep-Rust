use crate::BotError;
use serde_json::Value;
use sqlx::PgPool;
use time::OffsetDateTime;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AuditLogRow {
    pub id: i64,
    pub actor_id: i64,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub details: Option<Value>,
    pub created_at: OffsetDateTime,
}

pub async fn insert_audit_log(
    pool: &PgPool,
    actor_id: u64,
    action: &str,
    target_type: Option<&str>,
    target_id: Option<&str>,
    details: Option<Value>,
) -> Result<(), BotError> {
    sqlx::query(
        r#"
        INSERT INTO audit_log (actor_id, action, target_type, target_id, details)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(actor_id as i64)
    .bind(action)
    .bind(target_type)
    .bind(target_id)
    .bind(details)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn recent_audit_logs(pool: &PgPool, limit: i64) -> Result<Vec<AuditLogRow>, BotError> {
    let rows = sqlx::query_as::<_, AuditLogRow>(
        r#"
        SELECT id, actor_id, action, target_type, target_id, details, created_at
        FROM audit_log
        ORDER BY created_at DESC, id DESC
        LIMIT $1
        "#,
    )
    .bind(limit.max(1).min(100))
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
