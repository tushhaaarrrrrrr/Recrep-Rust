use crate::{models::FormTable, BotError};
use serde_json::Value;
use sqlx::PgPool;
use time::OffsetDateTime;

#[derive(Debug, Clone)]
pub struct LookupHit {
    pub table: FormTable,
    pub form_id: i64,
    pub submitted_at: OffsetDateTime,
    pub status: String,
    pub data: Value,
}

pub async fn lookup_by_player(pool: &PgPool, ingame_username: &str) -> Result<Vec<LookupHit>, BotError> {
    let mut out = Vec::new();
    for &table in FormTable::all() {
        let condition = match table {
            FormTable::Recruitment => "ingame_username = $1 OR ingame_username % $1 OR discord_username = $1 OR submitter_display ILIKE '%' || $1 || '%'",
            FormTable::ProgressReport => "helper_mentions ILIKE '%' || $1 || '%' OR submitter_display ILIKE '%' || $1 || '%'",
            FormTable::PurchaseInvoice => "buyer_ingame = $1 OR buyer_nickname = $1",
            FormTable::MallShop => "ingame_name = $1 OR discord_nickname = $1",
            FormTable::Supplier => "supplied_item ILIKE '%' || $1 || '%' OR submitter_display ILIKE '%' || $1 || '%'",
            FormTable::DemolitionReport => "ingame_username = $1",
            FormTable::DemolitionRequest => "ingame_username = $1",
            FormTable::EvictionReport => "ingame_owner = $1",
            FormTable::ScrollCompletion => "submitter_display ILIKE '%' || $1 || '%'",
        };
        let sql = format!(
            "SELECT id, submitted_at, status, to_jsonb(t) AS data FROM {} t WHERE {} ORDER BY id DESC",
            table.table_name(),
            condition
        );
        let rows = sqlx::query_as::<_, (i64, OffsetDateTime, String, Value)>(&sql)
            .bind(ingame_username)
            .fetch_all(pool)
            .await?;
        for (form_id, submitted_at, status, data) in rows {
            out.push(LookupHit { table, form_id, submitted_at, status, data });
        }
    }
    Ok(out)
}

pub async fn recent_recruitment_duplicate(pool: &PgPool, ingame_username: &str) -> Result<bool, BotError> {
    let found: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM recruitment WHERE ingame_username = $1 AND status = 'approved' AND submitted_at >= NOW() - INTERVAL '90 days' LIMIT 1",
    )
    .bind(ingame_username)
    .fetch_optional(pool)
    .await?;
    Ok(found.is_some())
}


async fn lookup_table(
    pool: &PgPool,
    table: FormTable,
    condition: &str,
    needle: &str,
) -> Result<Vec<LookupHit>, BotError> {
    let sql = format!(
        "SELECT id, submitted_at, status, to_jsonb(t) AS data FROM {} t WHERE {} ORDER BY id DESC",
        table.table_name(),
        condition
    );
    let rows = sqlx::query_as::<_, (i64, OffsetDateTime, String, Value)>(&sql)
        .bind(needle)
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(form_id, submitted_at, status, data)| LookupHit { table, form_id, submitted_at, status, data })
        .collect())
}

pub async fn lookup_recruitment(pool: &PgPool, query: &str) -> Result<Vec<LookupHit>, BotError> {
    lookup_table(
        pool,
        FormTable::Recruitment,
        "ingame_username = $1 OR ingame_username % $1 OR discord_username = $1 OR submitter_display ILIKE '%' || $1 || '%'",
        query,
    )
    .await
}

pub async fn lookup_invoice(pool: &PgPool, buyer_ingame: &str) -> Result<Vec<LookupHit>, BotError> {
    lookup_table(
        pool,
        FormTable::PurchaseInvoice,
        "buyer_ingame = $1 OR buyer_nickname = $1 OR submitter_display ILIKE '%' || $1 || '%'",
        buyer_ingame,
    )
    .await
}

pub async fn lookup_mall_shop(pool: &PgPool, query: &str) -> Result<Vec<LookupHit>, BotError> {
    lookup_table(
        pool,
        FormTable::MallShop,
        "ingame_name = $1 OR discord_nickname = $1 OR shop_number = $1 OR banner_color ILIKE '%' || $1 || '%'",
        query,
    )
    .await
}
