use crate::{
    db::{audit, forms, guild, staff},
    embeds::log::build_form_log_embed,
    models::{FormTable, GuildConfigRow},
    services::storage,
    BotError, Data,
};
use serde_json::{Map, Value};
use serenity::all::{Attachment, ChannelId};
use serenity::builder::CreateMessage;
use poise::CreateReply;

pub async fn ensure_level(data: &Data, user_id: u64, needed: u8) -> Result<(), BotError> {
    let level = crate::services::role_service::permission_level(&data.pool, user_id).await?;
    if user_id == data.config.owner_id {
        return Ok(());
    }
    if level < needed {
        return Err(BotError::Unauthorized);
    }
    Ok(())
}

pub async fn upload_screenshot_urls(data: &Data, attachments: &[Attachment]) -> Result<Vec<String>, BotError> {
    if attachments.is_empty() {
        return Ok(Vec::new());
    }
    storage::upload_multiple(&data.s3_client, &data.config, attachments).await
}

pub fn screenshot_urls_to_string(urls: &[String]) -> String {
    urls.join(",")
}

pub fn form_log_channel_id(config: &GuildConfigRow, table: FormTable) -> Option<i64> {
    match table {
        FormTable::Recruitment => config.recruitment_channel_id,
        FormTable::ProgressReport => config.progress_channel_id,
        FormTable::PurchaseInvoice => config.invoice_channel_id,
        FormTable::MallShop => config.mall_shop_channel_id,
        FormTable::Supplier => config.supplier_channel_id,
        FormTable::DemolitionReport | FormTable::DemolitionRequest => config.demolition_channel_id,
        FormTable::EvictionReport => config.eviction_channel_id,
        FormTable::ScrollCompletion => config.scroll_channel_id,
    }
}

/// Submit a form and save the ephemeral confirmation message IDs so they can
/// be cleaned up when the form is later approved or denied.
pub async fn submit_form(
    ctx: &crate::Context<'_>,
    table: FormTable,
    mut fields: Map<String, Value>,
    screenshot_urls: Vec<String>,
) -> Result<i64, BotError> {
    let data = ctx.data();
    let user = ctx.author();
    let rate_key = format!("submit:{}", table.table_name());
    let refill_per_sec = 10.0 / 3600.0;
    if !data.cache.try_acquire_rate_limit(user.id.get(), &rate_key, 10, refill_per_sec) {
        let _ = audit::insert_audit_log(
            &data.pool,
            user.id.get(),
            "rate_limited",
            Some(table.table_name()),
            None,
            Some(serde_json::json!({"action": "submit_form", "table": table.table_name()})),
        ).await;
        return Err(BotError::RateLimited(format!("submission rate limit reached for {}", table.table_name())));
    }
    staff::upsert_staff_member(&data.pool, user.id.get(), Some(&user.name)).await?;
    fields.insert("submitted_by".into(), Value::from(user.id.get() as i64));
    fields.insert("submitter_display".into(), Value::from(user.name.clone()));
    fields.insert("screenshot_urls".into(), Value::from(screenshot_urls_to_string(&screenshot_urls)));
    let form_value = Value::Object(fields.iter().map(|(k, v)| (k.clone(), v.clone())).collect());
    let map: std::collections::HashMap<String, Value> = fields.into_iter().collect();
    let id = forms::insert_form(&data.pool, table, &map).await?;

    if let Some(guild_id) = ctx.guild_id() {
        if let Some(conf) = guild::get_guild_config(&data.pool, guild_id.get()).await? {
            if let Some(channel_id) = form_log_channel_id(&conf, table) {
                let approval_channel = conf.approval_channel_id;
                if Some(channel_id) != approval_channel {
                    let log_embed = build_form_log_embed(table, table.display_id(id), "submitted", &user.name, &form_value, None);
                    let _ = ChannelId::new(channel_id as u64)
                        .send_message(
                            &ctx.serenity_context().http,
                            CreateMessage::new()
                                .content(format!("New {} form submitted: {}", table.table_name(), table.display_id(id)))
                                .embed(log_embed),
                        )
                        .await;
                }
            }
            if let Some(approval_channel) = conf.approval_channel_id {
                let approval_id = table.display_id(id);
                let embed = crate::embeds::submission::build_submission_embed(table, approval_id.clone(), &user.name, &form_value);
                let components = crate::interactions::approval_buttons::approval_components(table, id, false);
                if let Ok(msg) = ChannelId::new(approval_channel as u64)
                    .send_message(
                        &ctx.serenity_context().http,
                        serenity::builder::CreateMessage::new().embed(embed).components(components),
                    )
                    .await
                {
                    let _ = forms::set_approval_message_id(&data.pool, table, id, msg.id.get()).await;
                }
            }
        }
    }

    Ok(id)
}

/// Send an ephemeral confirmation reply and persist the message ID so it can
/// be auto-deleted later (when the form is approved or denied).
///
/// Call this instead of `ctx.say(...)` in every form submission command.
pub async fn reply_ephemeral_and_track(
    ctx: &crate::Context<'_>,
    table: FormTable,
    form_id: i64,
    text: impl Into<String>,
) -> Result<(), BotError> {
    let reply = ctx
        .send(CreateReply::default().content(text).ephemeral(true))
        .await?;
    // Retrieve the underlying message so we can store its ID.
    if let Ok(msg) = reply.into_message().await {
        let _ = forms::set_confirmation_ids(
            &ctx.data().pool,
            table,
            form_id,
            msg.id.get(),
            msg.channel_id.get(),
        )
        .await;
    }
    Ok(())
}

pub fn map_from_pairs<I, K>(pairs: I) -> Map<String, Value>
where
    I: IntoIterator<Item = (K, Value)>,
    K: Into<String>,
{
    pairs.into_iter().map(|(k, v)| (k.into(), v)).collect()
}
