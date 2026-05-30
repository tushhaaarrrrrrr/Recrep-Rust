use crate::{
    db::{audit, forms, guild},
    embeds::{log as log_embed, palette, submission::build_submission_embed},
    interactions::approval_buttons::{approval_components, process_approval},
    models::FormStatus,
    BotError,
};
use serenity::builder::{CreateEmbed, CreateEmbedFooter, CreateMessage};

const PER_PAGE: usize = 15;

async fn load_queue(
    status: FormStatus,
    pool: &sqlx::PgPool,
) -> Result<Vec<crate::models::PendingFormRef>, BotError> {
    let mut rows = forms::get_all_pending(pool).await?;
    rows.retain(|r| r.status == status);
    rows.sort_unstable_by_key(|r| r.submitted_at);
    Ok(rows)
}

fn queue_embed(
    title: &str,
    description: &str,
    rows: &[crate::models::PendingFormRef],
    page: usize,
    total_pages: usize,
) -> CreateEmbed {
    let color = if description.contains("hold") {
        palette::AMBER
    } else {
        palette::BLURPLE
    };

    let mut embed = CreateEmbed::new()
        .title(title)
        .color(color)
        .description(description)
        .footer(CreateEmbedFooter::new(format!("Page {page}/{total_pages}")));

    for row in rows {
        embed = embed.field(
            row.table.display_id(row.id),
            format!(
                "{} · <t:{}:R> · <@{}>",
                row.table.display_label(),
                row.submitted_at.unix_timestamp(),
                row.submitted_by
            ),
            false,
        );
    }
    embed
}

fn paginate<T>(rows: &[T], page: usize) -> (usize, usize, usize, usize) {
    let total_pages = rows.len().max(1).div_ceil(PER_PAGE);
    let page = page.clamp(1, total_pages);
    let start = (page - 1) * PER_PAGE;
    let end = (start + PER_PAGE).min(rows.len());
    (page, total_pages, start, end)
}

/// View all pending forms awaiting approval with pagination support.
#[poise::command(slash_command)]
pub async fn list_pending(
    ctx: crate::Context<'_>,
    page: Option<usize>,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 2).await?;
    let rows = load_queue(FormStatus::Pending, &ctx.data().pool).await?;
    if rows.is_empty() {
        ctx.say("✅ No pending forms — queue is clear.").await?;
        return Ok(());
    }
    let (page, total_pages, start, end) = paginate(&rows, page.unwrap_or(1));
    let embed = queue_embed(
        "📋 Pending Queue",
        &format!("**{}** forms awaiting approval", rows.len()),
        &rows[start..end],
        page,
        total_pages,
    );
    ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true)).await?;
    Ok(())
}

/// View all forms currently on hold.
#[poise::command(slash_command)]
pub async fn list_held(
    ctx: crate::Context<'_>,
    page: Option<usize>,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 2).await?;
    let rows = load_queue(FormStatus::Hold, &ctx.data().pool).await?;
    if rows.is_empty() {
        ctx.say("✅ No forms on hold.").await?;
        return Ok(());
    }
    let (page, total_pages, start, end) = paginate(&rows, page.unwrap_or(1));
    let embed = queue_embed(
        "⏸️ Held Queue",
        &format!("**{}** forms currently on hold", rows.len()),
        &rows[start..end],
        page,
        total_pages,
    );
    ctx.send(poise::CreateReply::default().embed(embed).ephemeral(true)).await?;
    Ok(())
}

/// Resubmit a previously pending form to the approval channel for reconsideration.
#[poise::command(slash_command)]
pub async fn resend_pending(
    ctx: crate::Context<'_>,
    form_id: String,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 3).await?;

    let (prefix, id) = form_id
        .split_once('_')
        .ok_or_else(|| BotError::ParseError("form_id must look like rec_42".into()))?;
    let table = crate::models::FormTable::from_prefix(prefix)
        .ok_or_else(|| BotError::InvalidTable(prefix.into()))?;
    let form_id: i64 = id
        .parse()
        .map_err(|_| BotError::ParseError("invalid form id".into()))?;

    let status = forms::get_form_status(&ctx.data().pool, table, form_id)
        .await?
        .ok_or(BotError::FormNotFound)?;
    if !status.is_active() {
        return Err(BotError::FormAlreadyProcessed(status));
    }

    let form_json = forms::get_full_form(&ctx.data().pool, table, form_id)
        .await?
        .ok_or(BotError::FormNotFound)?;
    let guild_id = ctx
        .guild_id()
        .ok_or_else(|| BotError::Config("this command must be used in a guild".into()))?;
    let config = guild::get_guild_config(&ctx.data().pool, guild_id.get())
        .await?
        .ok_or_else(|| BotError::Config("guild config missing".into()))?;
    let approval_channel = config
        .approval_channel_id
        .ok_or_else(|| BotError::Config("approval channel not configured".into()))?;

    // Remove the old approval message if present.
    if let Some(old_msg_id) = form_json.get("approval_message_id").and_then(|v| v.as_i64()) {
        if let Some(old_ch) = form_json.get("approval_channel_id").and_then(|v| v.as_i64()) {
            let _ = serenity::all::ChannelId::new(old_ch as u64)
                .delete_message(ctx.http(), old_msg_id as u64)
                .await;
        }
    }

    let submitter = form_json
        .get("submitter_display")
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown");
    let embed = build_submission_embed(table, table.display_id(form_id), submitter, &form_json);
    let msg = serenity::all::ChannelId::new(approval_channel as u64)
        .send_message(
            ctx.http(),
            CreateMessage::new()
                .embed(embed)
                .components(approval_components(table, form_id, false)),
        )
        .await?;
    forms::set_approval_message_id(&ctx.data().pool, table, form_id, msg.id.get()).await?;

    if let Some(channel_id) = crate::commands::common::form_log_channel_id(&config, table) {
        if Some(channel_id) != config.approval_channel_id {
            let log_embed = log_embed::build_form_log_embed(
                table,
                table.display_id(form_id),
                "resubmitted",
                &ctx.author().name,
                &form_json,
                None,
            );
            let _ = serenity::all::ChannelId::new(channel_id as u64)
                .send_message(
                    ctx.http(),
                    CreateMessage::new()
                        .content(format!(
                            "{} resent for review: {}",
                            table.table_name(),
                            table.display_id(form_id)
                        ))
                        .embed(log_embed),
                )
                .await;
        }
    }

    // This reply is ephemeral (ctx was deferred_ephemeral above) so it never
    // clutters the channel and does not need to be tracked for deletion.
    ctx.say(format!("↩️ Resent {} to approval channel.", table.display_id(form_id))).await?;
    let _ = audit::insert_audit_log(
        &ctx.data().pool,
        ctx.author().id.get(),
        "resend_pending",
        Some(table.table_name()),
        Some(&form_id.to_string()),
        None,
    )
    .await;
    Ok(())
}

/// Approve all pending and held forms in the queue, awarding reputation to each submitter.
#[poise::command(slash_command)]
pub async fn approve_all(ctx: crate::Context<'_>) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 3).await?;
    let pending = forms::get_all_pending(&ctx.data().pool).await?;
    let guild_id = ctx.guild_id();
    let (mut approved, mut skipped, mut failed) = (0usize, 0usize, 0usize);

    for item in pending.into_iter().filter(|item| item.status.is_active()) {
        let form_json = match forms::get_full_form(&ctx.data().pool, item.table, item.id).await? {
            Some(v) => v,
            None => {
                skipped += 1;
                continue;
            }
        };
        match process_approval(
            ctx.serenity_context(),
            ctx.data(),
            item.table,
            item.id,
            &form_json,
            ctx.author().id.get(),
            &ctx.author().name,
            guild_id,
        )
        .await
        {
            Ok(_) => approved += 1,
            Err(err) => {
                failed += 1;
                tracing::error!(
                    error = %err,
                    table = item.table.table_name(),
                    form_id = item.id,
                    user_id = ctx.author().id.get(),
                    "approve_all item failed"
                );
            }
        }
    }

    ctx.say(format!(
        "✅ Approved **{approved}** · skipped **{skipped}** · failed **{failed}**"
    ))
    .await?;
    Ok(())
}

/// Deny all pending forms in bulk with an optional reason.
#[poise::command(slash_command)]
pub async fn bulk_deny(
    ctx: crate::Context<'_>,
    reason: Option<String>,
) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 3).await?;
    let pending = forms::get_all_pending(&ctx.data().pool).await?;
    let note = reason.as_deref();
    let mut denied = 0usize;

    for item in pending {
        if forms::deny_form(
            &ctx.data().pool,
            item.table,
            item.id,
            ctx.author().id.get(),
            note,
        )
        .await?
        {
            denied += 1;
            let _ = audit::insert_audit_log(
                &ctx.data().pool,
                ctx.author().id.get(),
                "bulk_deny_item",
                Some(item.table.table_name()),
                Some(&item.id.to_string()),
                Some(serde_json::json!({ "reason": note })),
            )
            .await;
        }
    }

    ctx.say(format!("❌ Denied **{denied}** forms.")).await?;
    Ok(())
}
