use crate::{
    models::{FormStatus, FormTable, PendingFormRef},
    BotError,
};
use serde_json::Value;
use sqlx::{postgres::Postgres, QueryBuilder, PgPool};
use std::collections::HashMap;
use time::OffsetDateTime;

fn allowed_common_insert_fields() -> &'static [&'static str] {
    &["submitted_by", "submitter_display", "screenshot_urls"]
}

fn constrained_text_values(field: &str) -> Option<&'static [&'static str]> {
    match field {
        "project_type" => Some(&["complex", "roads", "plots", "general"]),
        "purchase_type" => Some(&["premium", "normal", "staff", "spawn_house"]),
        "payment_frequency" => Some(&["daily", "weekly", "monthly", "yearly"]),
        "difficulty_to_obtain" => Some(&["easy", "medium", "hard", "very_hard", "extreme"]),
        "removal_status" => Some(&["yes", "no", "tbd"]),
        "priority" => Some(&["low", "normal", "high", "urgent"]),
        "eviction_reason" => Some(&["inactivity", "rule_violation", "other"]),
        "scroll_type" => Some(&["common", "special", "epic", "mythic", "legendary", "mystery", "spawn_egg"]),
        _ => None,
    }
}

fn validate_constrained_value(field: &str, value: &Value) -> Result<(), BotError> {
    let Some(choices) = constrained_text_values(field) else {
        return Ok(());
    };
    let Some(value) = value.as_str() else {
        return Err(BotError::Validation(vec![format!("{field} must be a text choice")]));
    };
    if choices.contains(&value) {
        Ok(())
    } else {
        Err(BotError::Validation(vec![format!("{field} must be one of: {}", choices.join(", "))]))
    }
}

fn allowed_insertable_fields(table: FormTable) -> &'static [&'static str] {
    match table {
        FormTable::Recruitment => &[
            "submitted_by",
            "submitter_display",
            "screenshot_urls",
            "ingame_username",
            "discord_username",
            "discord_user_id",
            "age",
            "nickname",
            "plots",
            "referred_by",
        ],
        FormTable::ProgressReport => &[
            "submitted_by",
            "submitter_display",
            "screenshot_urls",
            "project_name",
            "project_type",
            "time_spent",
            "hours_parsed",
            "note",
            "helper_mentions",
            "helper_ids",
        ],
        FormTable::PurchaseInvoice => &[
            "submitted_by",
            "submitter_display",
            "screenshot_urls",
            "buyer_nickname",
            "buyer_ingame",
            "purchase_type",
            "num_plots",
            "total_plots",
            "banner_color",
            "shop_number",
            "house_number",
            "amount_deposited",
            "seller_display",
        ],
        FormTable::MallShop => &[
            "submitted_by",
            "submitter_display",
            "screenshot_urls",
            "ingame_name",
            "discord_nickname",
            "amount_of_shops",
            "total_amount",
            "payment_frequency",
            "paid_periods",
            "banner_color",
            "shop_number",
            "notes",
        ],
        FormTable::Supplier => &[
            "submitted_by",
            "submitter_display",
            "screenshot_urls",
            "supplied_item",
            "quantity",
            "difficulty_to_obtain",
            "time_spent",
        ],
        FormTable::DemolitionReport => &[
            "submitted_by",
            "submitter_display",
            "screenshot_urls",
            "ingame_username",
            "removal_status",
            "stashed_items",
            "plot_count",
            "reason",
        ],
        FormTable::DemolitionRequest => &[
            "submitted_by",
            "submitter_display",
            "screenshot_urls",
            "ingame_username",
            "reason",
            "priority",
        ],
        FormTable::EvictionReport => &[
            "submitted_by",
            "submitter_display",
            "screenshot_urls",
            "ingame_owner",
            "items_stored",
            "inactivity_days",
            "inactivity_period",
            "eviction_reason",
        ],
        FormTable::ScrollCompletion => &[
            "submitted_by",
            "submitter_display",
            "screenshot_urls",
            "scroll_type",
            "items_stored",
        ],
    }
}

fn bind_json_value<'a>(builder: &mut QueryBuilder<'a, Postgres>, key: &str, value: &'a Value) -> Result<(), BotError> {
    if key == "helper_ids" {
        if let Some(arr) = value.as_array() {
            let ids: Vec<i64> = arr.iter().filter_map(|v| v.as_i64()).collect();
            builder.push_bind(ids);
            return Ok(());
        }
    }

    match value {
        Value::String(s) => builder.push_bind(s),
        Value::Bool(b) => builder.push_bind(*b),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                builder.push_bind(i)
            } else if let Some(f) = n.as_f64() {
                builder.push_bind(f)
            } else {
                return Err(BotError::ParseError(format!("unsupported number for {key}")));
            }
        }
        Value::Array(_) => {
            builder.push_bind(serde_json::to_string(value).map_err(|e| BotError::Internal(e.into()))?)
        }
        Value::Null => builder.push_bind(Option::<String>::None),
        Value::Object(_) => builder.push_bind(serde_json::to_string(value).map_err(|e| BotError::Internal(e.into()))?),
    };
    Ok(())
}

fn table_sql(table: FormTable) -> &'static str {
    table.table_name()
}

fn allowed_editable_fields(table: FormTable) -> &'static [&'static str] {
    match table {
        FormTable::Recruitment => &["ingame_username", "discord_username", "discord_user_id", "age", "nickname", "plots", "referred_by"],
        FormTable::ProgressReport => &["project_name", "project_type", "time_spent", "note", "helper_mentions"],
        FormTable::PurchaseInvoice => &["buyer_nickname", "buyer_ingame", "purchase_type", "amount_deposited", "num_plots", "total_plots", "banner_color", "shop_number", "house_number"],
        FormTable::MallShop => &["ingame_name", "discord_nickname", "amount_of_shops", "total_amount", "payment_frequency", "paid_periods", "banner_color", "shop_number", "notes"],
        FormTable::Supplier => &["supplied_item", "quantity", "difficulty_to_obtain", "time_spent"],
        FormTable::DemolitionReport => &["ingame_username", "removal_status", "stashed_items", "plot_count", "reason"],
        FormTable::DemolitionRequest => &["ingame_username", "reason", "priority"],
        FormTable::EvictionReport => &["ingame_owner", "items_stored", "inactivity_period", "inactivity_days", "eviction_reason"],
        FormTable::ScrollCompletion => &["scroll_type", "items_stored"],
    }
}

pub async fn insert_form(pool: &PgPool, table: FormTable, fields: &HashMap<String, Value>) -> Result<i64, BotError> {
    let allowed = allowed_insertable_fields(table);
    let mut keys: Vec<&String> = fields.keys().collect();
    keys.sort();
    for key in &keys {
        if !allowed.contains(&key.as_str()) {
            return Err(BotError::InvalidField((*key).clone()));
        }
    }

    for required in allowed_common_insert_fields() {
        if !fields.contains_key(*required) {
            return Err(BotError::InvalidField(format!("missing required field: {required}")));
        }
    }

    for (key, value) in fields {
        validate_constrained_value(key, value)?;
    }

    let mut builder = QueryBuilder::<Postgres>::new(format!("INSERT INTO {} (", table_sql(table)));
    let mut first = true;
    for key in &keys {
        if !first { builder.push(", "); }
        first = false;
        builder.push((*key).as_str());
    }
    builder.push(") VALUES (");
    first = true;
    for key in &keys {
        if !first { builder.push(", "); }
        first = false;
        let value = fields.get(*key).ok_or_else(|| BotError::InvalidField((*key).clone()))?;
        bind_json_value(&mut builder, key, value)?;
    }
    builder.push(") RETURNING id");
    let row = builder.build_query_scalar::<i64>().fetch_one(pool).await?;
    Ok(row)
}

pub async fn approve_form(pool: &PgPool, table: FormTable, form_id: i64, approver_id: u64) -> Result<bool, BotError> {
    let sql = format!(
        "UPDATE {} SET status = 'approved', approved_by = $2, approved_at = NOW() WHERE id = $1 AND status IN ('pending','hold')",
        table_sql(table)
    );
    let rows = sqlx::query(&sql)
        .bind(form_id)
        .bind(approver_id as i64)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(rows > 0)
}

pub async fn deny_form(pool: &PgPool, table: FormTable, form_id: i64, denier_id: u64, reason: Option<&str>) -> Result<bool, BotError> {
    let sql = format!(
        "UPDATE {} SET status = 'denied', denied_by = $2, denied_at = NOW(), denial_reason = $3 WHERE id = $1 AND status IN ('pending','hold')",
        table_sql(table)
    );
    let rows = sqlx::query(&sql)
        .bind(form_id)
        .bind(denier_id as i64)
        .bind(reason)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(rows > 0)
}

pub async fn hold_form(pool: &PgPool, table: FormTable, form_id: i64, holder_id: u64, note: Option<&str>) -> Result<bool, BotError> {
    let sql = format!(
        "UPDATE {} SET status = 'hold', held_by = $2, held_at = NOW(), hold_note = $3 WHERE id = $1 AND status = 'pending'",
        table_sql(table)
    );
    let rows = sqlx::query(&sql)
        .bind(form_id)
        .bind(holder_id as i64)
        .bind(note)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(rows > 0)
}

pub async fn get_form_status(pool: &PgPool, table: FormTable, form_id: i64) -> Result<Option<FormStatus>, BotError> {
    let sql = format!("SELECT status FROM {} WHERE id = $1", table_sql(table));
    let status: Option<String> = sqlx::query_scalar(&sql)
        .bind(form_id)
        .fetch_optional(pool)
        .await?;
    Ok(status.as_deref().and_then(FormStatus::from_str))
}

pub async fn get_full_form(pool: &PgPool, table: FormTable, form_id: i64) -> Result<Option<Value>, BotError> {
    let sql = format!("SELECT to_jsonb(t) FROM {} t WHERE id = $1", table_sql(table));
    let row = sqlx::query_scalar::<_, Value>(&sql)
        .bind(form_id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn set_approval_message_id(pool: &PgPool, table: FormTable, form_id: i64, msg_id: u64) -> Result<(), BotError> {
    let sql = format!("UPDATE {} SET approval_message_id = $2 WHERE id = $1", table_sql(table));
    sqlx::query(&sql)
        .bind(form_id)
        .bind(msg_id as i64)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn set_confirmation_ids(pool: &PgPool, table: FormTable, form_id: i64, msg_id: u64, channel_id: u64) -> Result<(), BotError> {
    let sql = format!(
        "UPDATE {} SET confirmation_msg_id = $2, confirmation_channel_id = $3 WHERE id = $1",
        table_sql(table)
    );
    sqlx::query(&sql)
        .bind(form_id)
        .bind(msg_id as i64)
        .bind(channel_id as i64)
        .execute(pool)
        .await?;
    Ok(())
}


pub async fn set_resend_confirmation_ids(pool: &PgPool, table: FormTable, form_id: i64, msg_id: u64, channel_id: u64) -> Result<(), BotError> {
    let sql = format!(
        "UPDATE {} SET resend_confirmation_msg_id = $2, resend_confirmation_channel_id = $3 WHERE id = $1",
        table_sql(table)
    );
    sqlx::query(&sql)
        .bind(form_id)
        .bind(msg_id as i64)
        .bind(channel_id as i64)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_form_field(
    pool: &PgPool,
    table: FormTable,
    form_id: i64,
    field: &str,
    value: Value,
    editor_id: u64,
) -> Result<(), BotError> {
    if !allowed_editable_fields(table).contains(&field) {
        return Err(BotError::InvalidField(field.to_string()));
    }
    validate_constrained_value(field, &value)?;
    let sql = format!(
        "UPDATE {} SET {} = $2, edit_count = COALESCE(edit_count,0) + 1, last_edited_by = $3, last_edited_at = NOW() WHERE id = $1 AND status IN ('pending','hold')",
        table_sql(table),
        field
    );
    let mut q = sqlx::query(&sql).bind(form_id);
    match value {
        Value::String(s) => q = q.bind(s),
        Value::Bool(b) => q = q.bind(b),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                q = q.bind(i);
            } else if let Some(f) = n.as_f64() {
                q = q.bind(f);
            } else {
                return Err(BotError::ParseError("invalid number".into()));
            }
        }
        Value::Null => q = q.bind(Option::<String>::None),
        Value::Array(arr) => {
            let json = serde_json::to_string(&arr).map_err(|e| BotError::Internal(e.into()))?;
            q = q.bind(json);
        }
        Value::Object(obj) => {
            let json = serde_json::to_string(&obj).map_err(|e| BotError::Internal(e.into()))?;
            q = q.bind(json);
        }
    };
    q = q.bind(editor_id as i64);
    let rows = q.execute(pool).await?.rows_affected();
    if rows == 0 {
        return Err(BotError::FormNotFound);
    }
    Ok(())
}

pub async fn get_all_pending(pool: &PgPool) -> Result<Vec<PendingFormRef>, BotError> {
    let mut out = Vec::new();
    for &table in FormTable::all() {
        let sql = format!(
            r#"
            SELECT id, submitted_by, submitter_display, submitted_at, status
            FROM {} WHERE status IN ('pending','hold') ORDER BY submitted_at ASC
            "#,
            table_sql(table)
        );
        let rows = sqlx::query_as::<_, (i64, i64, String, OffsetDateTime, String)>(&sql)
            .fetch_all(pool)
            .await?;
        for (id, submitted_by, submitter_display, submitted_at, status) in rows {
            out.push(PendingFormRef {
                table,
                id,
                submitted_by,
                submitter_display,
                submitted_at,
                status: FormStatus::from_str(&status).unwrap_or(FormStatus::Pending),
            });
        }
    }
    Ok(out)
}
