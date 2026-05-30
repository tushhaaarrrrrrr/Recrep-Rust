use crate::{
    db::{audit, forms, guild, mall_shop},
    embeds::{approval as approval_embed, denial as denial_embed, log as log_embed},
    models::{FormStatus, FormTable},
    services::{reputation as rep_service, role_service, storage, thread_manager},
    BotError, Data,
};
use serenity::all::{
    ActionRowComponent, ButtonStyle, ChannelId, ComponentInteraction, CreateActionRow, CreateButton,
    CreateInputText, CreateInteractionResponse, CreateModal,
    EditMessage, GuildId, InputTextStyle, ModalInteraction, UserId,
};
use serenity::builder::{CreateInteractionResponseMessage, CreateMessage};

fn parse_custom_id(id: &str) -> Option<(&str, FormTable, i64)> {
    let mut parts = id.split(':');
    let action = parts.next()?;
    let table = parts.next().and_then(FormTable::from_table_name)?;
    let form_id = parts.next()?.parse().ok()?;
    Some((action, table, form_id))
}

fn modal_custom_id(prefix: &str, table: FormTable, form_id: i64) -> String {
    format!("{}:{}:{}", prefix, table.table_name(), form_id)
}

fn parse_modal_custom_id(id: &str, prefix: &str) -> Option<(FormTable, i64)> {
    let mut parts = id.split(':');
    if parts.next()? != prefix {
        return None;
    }
    let table = parts.next().and_then(FormTable::from_table_name)?;
    let form_id = parts.next()?.parse().ok()?;
    Some((table, form_id))
}

pub fn approval_components(table: FormTable, form_id: i64, disabled: bool) -> Vec<CreateActionRow> {
    let approve = CreateButton::new(format!("approve:{}:{}", table.table_name(), form_id))
        .label("Approve")
        .style(ButtonStyle::Success)
        .disabled(disabled);
    let deny = CreateButton::new(format!("deny:{}:{}", table.table_name(), form_id))
        .label("Deny")
        .style(ButtonStyle::Danger)
        .disabled(disabled);
    let hold = CreateButton::new(format!("hold:{}:{}", table.table_name(), form_id))
        .label("Hold")
        .style(ButtonStyle::Secondary)
        .disabled(disabled);
    vec![CreateActionRow::Buttons(vec![approve, deny, hold])]
}

fn screenshot_urls_from_value(value: &serde_json::Value) -> Vec<String> {
    crate::embeds::parse_screenshot_urls(value)
}

fn modal_reason(modal: &ModalInteraction, field_id: &str) -> Option<String> {
    let mut collected = String::new();
    for row in &modal.data.components {
        for component in &row.components {
            if let ActionRowComponent::InputText(input) = component {
                if input.custom_id == field_id {
                    if let Some(value) = &input.value {
                        collected.push_str(value.trim());
                    }
                }
            }
        }
    }
    let trimmed = collected.trim();
    if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
}

async fn delete_form_messages(
    ctx: &serenity::client::Context,
    form_json: &serde_json::Value,
    // The approval channel ID from guild config — needed to delete the pending
    // approval embed because that channel is not stored on the form row itself.
    approval_channel_id: Option<u64>,
) {
    // Delete the submitter's ephemeral confirmation message (best-effort;
    // ephemerals cannot actually be deleted via API but the DB record is harmless).
    if let Some(msg_id) = form_json.get("confirmation_msg_id").and_then(|v| v.as_i64()) {
        if let Some(ch) = form_json.get("confirmation_channel_id").and_then(|v| v.as_i64()) {
            let _ = ChannelId::new(ch as u64).delete_message(ctx.http.clone(), msg_id as u64).await;
        }
    }
    // Delete the pending approval embed (the one with Approve/Deny/Hold buttons).
    // For approvals this was already deleted by the button handler before process_approval
    // is called; for denials the message is still live and must be cleaned up.
    if let Some(approval_channel) = approval_channel_id {
        if let Some(msg_id) = form_json.get("approval_message_id").and_then(|v| v.as_i64()) {
            let _ = ChannelId::new(approval_channel)
                .delete_message(ctx.http.clone(), msg_id as u64)
                .await;
        }
    }
}

async fn guild_config(data: &Data, guild_id: Option<GuildId>) -> Result<Option<crate::models::GuildConfigRow>, BotError> {
    match guild_id {
        Some(guild_id) => Ok(guild::get_guild_config(&data.pool, guild_id.get()).await?),
        None => Ok(None),
    }
}

async fn refresh_message_components(ctx: &serenity::client::Context, interaction: &ComponentInteraction, enabled: bool) {
    let custom_id = &interaction.data.custom_id;
    if let Some((_, table, form_id)) = parse_custom_id(custom_id) {
        let _ = interaction
            .channel_id
            .edit_message(ctx.http.clone(), interaction.message.id, EditMessage::new().components(approval_components(table, form_id, !enabled)))
            .await;
    }
}


#[derive(Debug, Clone)]
pub struct ApprovalProcessResult {
    pub display_id: String,
    pub approval_message_id: Option<u64>,
    pub approval_channel_id: Option<u64>,
    /// Non-fatal warnings about role/nickname assignment that staff should see.
    pub warnings: Vec<String>,
}

pub async fn process_approval(
    ctx: &serenity::client::Context,
    data: &Data,
    table: FormTable,
    form_id: i64,
    form_json: &serde_json::Value,
    approver_id: u64,
    approver_name: &str,
    current_guild: Option<GuildId>,
) -> Result<ApprovalProcessResult, BotError> {
    let display_id = table.display_id(form_id);
    let config = guild_config(data, current_guild).await?;
    let approval_channel_id = config.as_ref().and_then(|c| c.approval_channel_id).map(|id| id as u64);
    let ok = forms::approve_form(&data.pool, table, form_id, approver_id).await?;
    if !ok {
        return Err(BotError::FormAlreadyProcessed(FormStatus::Approved));
    }

    let guild_id = current_guild.map(|g| g.get()).unwrap_or_default();
    let submitter_id = form_json.get("submitted_by").and_then(|v| v.as_i64()).map(|v| v as u64);
    if let Some(submitter_id) = submitter_id {
        let scroll_type = form_json.get("scroll_type").and_then(|v| v.as_str());
        rep_service::award_submitter(
            &data.pool,
            &data.cache,
            submitter_id,
            table.table_name(),
            form_id,
            scroll_type,
            guild_id,
        )
        .await?;
        if table == FormTable::ProgressReport {
            let helper_ids: Vec<u64> = form_json
                .get("helper_ids")
                .and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_i64().map(|n| n as u64)).collect())
                .unwrap_or_default();
            rep_service::award_helpers(&data.pool, &helper_ids, form_id, guild_id).await?;
        }
    }
    rep_service::award_approver(&data.pool, &data.cache, approver_id, table.table_name(), form_id, guild_id).await?;
    data.cache.clear_leaderboards();

    if table == FormTable::MallShop {
        let _ = mall_shop::activate_mall_shop(&data.pool, form_id).await;
    }
    let mut warnings: Vec<String> = Vec::new();

    if table == FormTable::Recruitment {
        if let Some(guild_id) = current_guild {
            match role_service::assign_player_role_after_recruitment(ctx, data, form_json, form_id, guild_id).await {
                Ok(result) => {
                    if let Some(ref role_err) = result.role_error {
                        let w = format!("⚠️ Could not assign player role: {role_err}");
                        tracing::warn!(form_id, %role_err, "role assign failed after recruitment approval");
                        warnings.push(w);
                    }
                    if let Some(ref nick_err) = result.nick_error {
                        let w = format!("⚠️ Could not set nickname: {nick_err}");
                        tracing::warn!(form_id, %nick_err, "nickname set failed after recruitment approval");
                        warnings.push(w);
                    }
                }
                Err(e) => {
                    let w = format!("⚠️ Role/nickname assignment errored: {}", e.user_message());
                    tracing::error!(error = %e, form_id, "assign_player_role_after_recruitment returned Err");
                    warnings.push(w);
                }
            }
        }
    }

    if let Some(approval_channel) = approval_channel_id {
        let target_channel = ChannelId::new(approval_channel);
        let embed = approval_embed::build_approval_embed(table, display_id.clone(), approver_name, form_json);
        let msg = if let Some(guild_id) = current_guild {
            if let Ok(thread) = thread_manager::get_or_create_monthly_thread(ctx, guild_id, target_channel, table.thread_label()).await {
                thread.send_message(ctx.http.clone(), CreateMessage::new().embed(embed)).await.ok()
            } else {
                target_channel.send_message(ctx.http.clone(), CreateMessage::new().embed(embed)).await.ok()
            }
        } else {
            target_channel.send_message(ctx.http.clone(), CreateMessage::new().embed(embed)).await.ok()
        };
        if let Some(msg) = msg {
            let _ = forms::set_approval_message_id(&data.pool, table, form_id, msg.id.get()).await;
        }
    }

    if let Some(conf) = config.as_ref() {
        if let Some(channel_id) = crate::commands::common::form_log_channel_id(conf, table) {
            if Some(channel_id) != conf.approval_channel_id {
                let log_embed = log_embed::build_form_log_embed(table, display_id.clone(), "approved", approver_name, form_json, None);
                let _ = ChannelId::new(channel_id as u64)
                    .send_message(
                        ctx.http.clone(),
                        CreateMessage::new()
                            .content(format!("✅ {} approved: {}", table.display_label(), display_id))
                            .embed(log_embed),
                    )
                    .await;
            }
        }
    }

    delete_form_messages(ctx, form_json, approval_channel_id).await;
    let _ = audit::insert_audit_log(
        &data.pool,
        approver_id,
        "approve_form",
        Some(table.table_name()),
        Some(&form_id.to_string()),
        Some(serde_json::json!({"display_id": display_id, "approver": approver_name})),
    )
    .await;

    Ok(ApprovalProcessResult {
        display_id,
        approval_message_id: None,
        approval_channel_id,
        warnings,
    })
}

pub async fn handle_component(
    ctx: &serenity::client::Context,
    data: &Data,
    interaction: &ComponentInteraction,
) -> Result<bool, BotError> {
    let Some((action, table, form_id)) = parse_custom_id(&interaction.data.custom_id) else {
        return Ok(false);
    };
    let user_id = interaction.user.id.get();
    if user_id != data.config.owner_id {
        let level = role_service::permission_level(&data.pool, user_id).await?;
        if level < 3 {
            // Respond with an ephemeral "not allowed" instead of silently failing
            let _ = interaction
                .create_response(
                    ctx.http.clone(),
                    CreateInteractionResponse::Message(
                        CreateInteractionResponseMessage::new()
                            .content("❌ You don't have permission to do that.")
                            .ephemeral(true),
                    ),
                )
                .await;
            return Ok(true);
        }
    }

    let form_json = forms::get_full_form(&data.pool, table, form_id).await?.ok_or(BotError::FormNotFound)?;
    let submitter_id = form_json.get("submitted_by").and_then(|v| v.as_i64()).map(|v| v as u64);
    let approver_name = interaction.user.name.clone();
    let display_id = table.display_id(form_id);
    let current_guild = interaction.guild_id;

    match action {
        "approve" => {
            let _ = interaction.create_response(ctx.http.clone(), CreateInteractionResponse::Acknowledge).await;
            refresh_message_components(ctx, interaction, false).await;
            match process_approval(
                ctx,
                data,
                table,
                form_id,
                &form_json,
                user_id,
                &approver_name,
                current_guild,
            )
            .await
            {
                Ok(result) => {
                    // Delete the approval embed from the channel — it has been logged elsewhere.
                    let _ = interaction.message.delete(ctx.http.clone()).await;
                    // Ephemeral followup — only the acting staff member sees this.
                    let mut text = if let Some(submitter_id) = submitter_id {
                        format!("✅ Approved {display_id} and awarded <@{submitter_id}>.")
                    } else {
                        format!("✅ Approved {display_id}.")
                    };
                    if !result.warnings.is_empty() {
                        text.push('\n');
                        text.push_str(&result.warnings.join("\n"));
                    }
                    let _ = interaction
                        .create_followup(
                            ctx.http.clone(),
                            serenity::builder::CreateInteractionResponseFollowup::new()
                                .content(text)
                                .ephemeral(true),
                        )
                        .await;
                }
                Err(BotError::FormAlreadyProcessed(_)) => {
                    // Re-enable buttons so staff can see current state.
                    refresh_message_components(ctx, interaction, true).await;
                    let _ = interaction
                        .create_followup(
                            ctx.http.clone(),
                            serenity::builder::CreateInteractionResponseFollowup::new()
                                .content(format!("⚠️ {display_id} was already processed."))
                                .ephemeral(true),
                        )
                        .await;
                }
                Err(e) => {
                    refresh_message_components(ctx, interaction, true).await;
                    tracing::error!(error = %e, table = table.table_name(), form_id, user_id, "approve button failed");
                    let _ = interaction
                        .create_followup(
                            ctx.http.clone(),
                            serenity::builder::CreateInteractionResponseFollowup::new()
                                .content(format!("❌ Failed to approve {display_id}: {}", e.user_message()))
                                .ephemeral(true),
                        )
                        .await;
                }
            }
        }
        "deny" => {
            let modal = CreateModal::new(modal_custom_id("deny_modal", table, form_id), format!("Deny {display_id}"))
                .components(vec![CreateActionRow::InputText(
                    CreateInputText::new(InputTextStyle::Paragraph, "Denial reason (optional)", "deny_reason")
                        .required(false),
                )]);
            interaction.create_response(ctx.http.clone(), CreateInteractionResponse::Modal(modal)).await?;
        }
        "hold" => {
            let modal = CreateModal::new(modal_custom_id("hold_modal", table, form_id), format!("Hold {display_id}"))
                .components(vec![CreateActionRow::InputText(
                    CreateInputText::new(InputTextStyle::Paragraph, "Hold note (optional)", "hold_note")
                        .required(false),
                )]);
            interaction.create_response(ctx.http.clone(), CreateInteractionResponse::Modal(modal)).await?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

pub async fn handle_modal(
    ctx: &serenity::client::Context,
    data: &Data,
    modal: &ModalInteraction,
) -> Result<bool, BotError> {
    let Some((table, form_id)) = parse_modal_custom_id(&modal.data.custom_id, "deny_modal")
        .or_else(|| parse_modal_custom_id(&modal.data.custom_id, "hold_modal"))
    else {
        return Ok(false);
    };
    let is_hold = modal.data.custom_id.starts_with("hold_modal:");
    let reason = if is_hold {
        modal_reason(modal, "hold_note")
    } else {
        modal_reason(modal, "deny_reason")
    };

    // Acknowledge with a deferred ephemeral response — Discord requires a reply within 3 s,
    // and we want every status message to be visible only to the acting staff member.
    let _ = modal
        .create_response(
            ctx.http.clone(),
            CreateInteractionResponse::Defer(
                CreateInteractionResponseMessage::new().ephemeral(true),
            ),
        )
        .await;

    // Helper closure to send an ephemeral followup.
    macro_rules! ephemeral_followup {
        ($text:expr) => {
            let _ = modal
                .create_followup(
                    ctx.http.clone(),
                    serenity::builder::CreateInteractionResponseFollowup::new()
                        .content($text)
                        .ephemeral(true),
                )
                .await;
        };
    }

    let form_json = match forms::get_full_form(&data.pool, table, form_id).await {
        Ok(Some(v)) => v,
        Ok(None) => {
            ephemeral_followup!(format!("❌ Form {} not found.", table.display_id(form_id)));
            return Ok(true);
        }
        Err(e) => {
            tracing::error!(error = %e, table = table.table_name(), form_id, "modal: failed to fetch form");
            ephemeral_followup!("❌ Database error while fetching that form.");
            return Ok(true);
        }
    };

    let submitter_id = form_json.get("submitted_by").and_then(|v| v.as_i64()).map(|v| v as u64);
    let display_id = table.display_id(form_id);
    let user_id = modal.user.id.get();
    let config = guild_config(data, modal.guild_id).await?;

    if is_hold {
        match forms::hold_form(&data.pool, table, form_id, user_id, reason.as_deref()).await {
            Ok(true) => {}
            Ok(false) => {
                ephemeral_followup!(format!("⚠️ {display_id} was already processed."));
                return Ok(true);
            }
            Err(e) => {
                tracing::error!(error = %e, table = table.table_name(), form_id, user_id, "hold_modal: db error");
                ephemeral_followup!(format!("❌ Failed to hold {display_id}: {}", e.user_message()));
                return Ok(true);
            }
        }

        let _ = audit::insert_audit_log(
            &data.pool,
            user_id,
            "hold_form_modal",
            Some(table.table_name()),
            Some(&form_id.to_string()),
            Some(serde_json::json!({"note": reason})),
        ).await;

        // Disable the Approve/Deny/Hold buttons on the original approval message so
        // other staff know this form is now on hold and won't double-act on it.
        if let Some(msg_id) = form_json.get("approval_message_id").and_then(|v| v.as_i64()) {
            if let Some(ch_id) = form_json.get("approval_channel_id").and_then(|v| v.as_i64()) {
                let _ = ChannelId::new(ch_id as u64)
                    .edit_message(
                        ctx.http.clone(),
                        serenity::all::MessageId::new(msg_id as u64),
                        EditMessage::new().components(approval_components(table, form_id, true)),
                    )
                    .await;
            }
        }

        if let Some(conf) = config.as_ref() {
            if let Some(channel_id) = crate::commands::common::form_log_channel_id(conf, table) {
                let log_embed = log_embed::build_form_log_embed(table, display_id.clone(), "held", &modal.user.name, &form_json, reason.as_deref());
                let _ = ChannelId::new(channel_id as u64)
                    .send_message(
                        ctx.http.clone(),
                        CreateMessage::new()
                            .content(format!("⏸️ {} held: {}", table.display_label(), display_id))
                            .embed(log_embed),
                    )
                    .await;
            }
        }
        let reason_suffix = reason.as_deref().map(|r| format!(" — {r}")).unwrap_or_default();
        ephemeral_followup!(format!("⏸️ {display_id} placed on hold.{reason_suffix}"));
        return Ok(true);
    }

    // ── Deny path ──────────────────────────────────────────────────────────
    match forms::deny_form(&data.pool, table, form_id, user_id, reason.as_deref()).await {
        Ok(true) => {}
        Ok(false) => {
            ephemeral_followup!(format!("⚠️ {display_id} was already processed."));
            return Ok(true);
        }
        Err(e) => {
            tracing::error!(error = %e, table = table.table_name(), form_id, user_id, "deny_modal: db error");
            ephemeral_followup!(format!("❌ Failed to deny {display_id}: {}", e.user_message()));
            return Ok(true);
        }
    }

    // Clean up screenshots from S3
    for url in screenshot_urls_from_value(&form_json) {
        let _ = storage::delete_by_url(&data.s3_client, &data.config, &url).await;
    }
    let deny_approval_channel = config.as_ref().and_then(|c| c.approval_channel_id).map(|id| id as u64);
    delete_form_messages(ctx, &form_json, deny_approval_channel).await;

    let _ = audit::insert_audit_log(
        &data.pool,
        user_id,
        "deny_form_modal",
        Some(table.table_name()),
        Some(&form_id.to_string()),
        Some(serde_json::json!({"reason": reason})),
    ).await;

    if let Some(conf) = config.as_ref() {
        if let Some(channel_id) = crate::commands::common::form_log_channel_id(conf, table) {
            let log_embed = log_embed::build_form_log_embed(table, display_id.clone(), "denied", &modal.user.name, &form_json, reason.as_deref());
            let _ = ChannelId::new(channel_id as u64)
                .send_message(
                    ctx.http.clone(),
                    CreateMessage::new()
                        .content(format!("❌ {} denied: {}", table.display_label(), display_id))
                        .embed(log_embed),
                )
                .await;
        }
    }

    // DM the submitter their denial embed
    let denied_by = modal.user.name.clone();
    let embed = denial_embed::build_denial_embed(table.table_name(), display_id.clone(), &denied_by, reason.as_deref());
    if let Some(submitter_id) = submitter_id {
        if let Ok(user) = UserId::new(submitter_id).to_user(ctx.http.clone()).await {
            let _ = user.direct_message(ctx.http.clone(), CreateMessage::new().embed(embed)).await;
        }
    }

    let reason_suffix = reason.as_deref().map(|r| format!(" — {r}")).unwrap_or_default();
    ephemeral_followup!(format!("❌ Denied {display_id}.{reason_suffix}"));
    Ok(true)
}
