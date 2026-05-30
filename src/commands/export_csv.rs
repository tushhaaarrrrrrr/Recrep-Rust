use crate::{models::FormTable, services::storage, validation::choices::FormTableChoice, BotError};
use serenity::all::CreateAttachment;
use sqlx::Row;

fn csv_escape(value: &str) -> String {
    let needs_quotes = value.contains([',', '"', '\n', '\r']);
    if !needs_quotes {
        return value.to_string();
    }
    format!("\"{}\"", value.replace('"', "\"\""))
}

/// Export all forms from a table as a downloadable CSV file for data analysis and record keeping.
#[poise::command(slash_command)]
pub async fn export_csv(
    ctx: crate::Context<'_>,
    table: FormTableChoice,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 5).await?;

    let table_enum = FormTable::from_table_name(table.table_name())
        .ok_or_else(|| BotError::InvalidTable(table.table_name().into()))?;

    let sql = format!(
        "SELECT to_jsonb(t) AS data FROM {} t ORDER BY id DESC",
        table_enum.table_name()
    );
    let rows = sqlx::query(&sql)
        .fetch_all(&ctx.data().pool)
        .await?;

    let mut out = String::from("table,id,status,submitted_by,submitted_at,payload\n");
    for row in &rows {
        let data: serde_json::Value = row.try_get("data")?;
        let id = data.get("id").and_then(|v| v.as_i64()).unwrap_or_default();
        let status = data.get("status").and_then(|v| v.as_str()).unwrap_or("");
        let submitted_by = data.get("submitted_by").and_then(|v| v.as_i64()).unwrap_or_default();
        let submitted_at = data.get("submitted_at").and_then(|v| v.as_str()).unwrap_or("");
        let payload = serde_json::to_string(&data).unwrap_or_default();
        out.push_str(&format!(
            "{},{},{},{},{},{}\n",
            csv_escape(table_enum.table_name()),
            id,
            csv_escape(status),
            submitted_by,
            csv_escape(submitted_at),
            csv_escape(&payload),
        ));
    }

    // Prefer S3 upload so the link works in Discord (no 8 MB attachment cap,
    // no character-limit issues).  Falls back to a Discord file attachment if
    // S3 is unavailable or not publicly reachable.
    let key = format!("exports/{}-export.csv", table_enum.table_name());
    match storage::upload_html_report(&ctx.data().s3_client, &ctx.data().config, &key, &out).await {
        Ok(url) => {
            ctx.say(format!(
                "📥 Export ready for **{}** ({} rows): [Download CSV]({})",
                table_enum.display_label(),
                rows.len(),
                url,
            ))
            .await?;
        }
        Err(_) => {
            // Fallback: attach directly to the Discord message (≤ 8 MB).
            let filename = format!("{}-export.csv", table_enum.table_name());
            let attachment = CreateAttachment::bytes(out.into_bytes(), filename);
            ctx.send(
                poise::CreateReply::default()
                    .attachment(attachment)
                    .content(format!(
                        "📥 Export for **{}** ({} rows)",
                        table_enum.display_label(),
                        rows.len(),
                    )),
            )
            .await?;
        }
    }

    Ok(())
}
