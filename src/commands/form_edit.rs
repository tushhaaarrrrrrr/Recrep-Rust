use crate::{db::{audit, forms}, models::{FormStatus, FormTable}, BotError};
use serde_json::Value;

fn parse_value(raw: &str) -> Value {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("null") {
        return Value::Null;
    }
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return v;
    }
    Value::String(raw.to_string())
}

/// Modify a form's data fields for administrative corrections or updates (staff use only).
#[poise::command(slash_command)]
pub async fn form_edit(
    ctx: crate::Context<'_>,
    form_id: String,
    field: String,
    value: String,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    let Some((prefix, id)) = form_id.split_once('_') else {
        return Err(BotError::ParseError("form_id must look like rec_42".into()));
    };
    let table = FormTable::from_prefix(prefix).ok_or_else(|| BotError::InvalidTable(prefix.into()))?;
    let form_id: i64 = id.parse().map_err(|_| BotError::ParseError("invalid form id".into()))?;

    let form = forms::get_full_form(&ctx.data().pool, table, form_id).await?.ok_or(BotError::FormNotFound)?;
    let status = forms::get_form_status(&ctx.data().pool, table, form_id).await?.ok_or(BotError::FormNotFound)?;
    if !matches!(status, FormStatus::Pending | FormStatus::Hold) {
        return Err(BotError::FormAlreadyProcessed(status));
    }

    let owner = form.get("submitted_by").and_then(|v| v.as_i64()).unwrap_or_default() as u64;
    if owner != ctx.author().id.get() && ctx.author().id.get() != ctx.data().config.owner_id {
        return Err(BotError::Unauthorized);
    }

    if !ctx.data().cache.try_acquire_rate_limit(ctx.author().id.get(), "form_edit", 20, 20.0 / 3600.0) {
        let _ = audit::insert_audit_log(
            &ctx.data().pool,
            ctx.author().id.get(),
            "rate_limited",
            Some(table.table_name()),
            Some(&form_id.to_string()),
            Some(serde_json::json!({"action": "form_edit", "field": field})),
        ).await;
        return Err(BotError::RateLimited("form edits are temporarily rate limited".into()));
    }
    let parsed = parse_value(&value);
    forms::update_form_field(&ctx.data().pool, table, form_id, &field, parsed, ctx.author().id.get()).await?;
    let _ = audit::insert_audit_log(
        &ctx.data().pool,
        ctx.author().id.get(),
        "form_edit",
        Some(table.table_name()),
        Some(&form_id.to_string()),
        Some(serde_json::json!({"field": field, "form_id": form_id})),
    ).await;
    ctx.say(format!("Updated {}", table.display_id(form_id))).await?;
    Ok(())
}
