use crate::{db::{audit, guild, roles}, models::StaffRole, BotError, Data};
use serenity::all::{EditMember, GuildId, RoleId, UserId};
use serenity::client::Context;

pub async fn sync_co_mayor(pool: &sqlx::PgPool, user_id: u64) -> Result<(), BotError> {
    roles::sync_co_mayor(pool, user_id).await
}

pub async fn permission_level(pool: &sqlx::PgPool, user_id: u64) -> Result<u8, BotError> {
    roles::permission_level(pool, user_id).await
}

pub async fn get_all_roles(pool: &sqlx::PgPool, user_id: u64) -> Result<Vec<StaffRole>, BotError> {
    roles::get_all_roles(pool, user_id).await
}

#[derive(Debug, Clone)]
pub struct RoleAssignResult {
    pub role_assigned: bool,
    pub nick_set: bool,
    pub role_error: Option<String>,
    pub nick_error: Option<String>,
}

/// Discord server nicknames are capped at 32 characters.
/// Truncate by whole Unicode scalar values so we never cut mid-codepoint.
fn truncate_nickname(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    s.chars().take(max).collect()
}

/// Build the desired nickname: `Nickname (IngameName)`.
/// If the combined form exceeds 32 characters we try progressively shorter
/// variants rather than a hard character-chop:
///
///  1. Full form:  `Nickname (IngameName)`
///  2. If too long: truncate nickname to fit, keeping the `(IngameName)` suffix
///  3. If ingame name itself is already >28 chars: just truncate the whole thing
fn build_nickname(nickname: &str, ingame: &str) -> String {
    const MAX: usize = 32;

    let nick = nickname.trim();
    let ig = ingame.trim();

    if ig.is_empty() {
        return truncate_nickname(nick, MAX);
    }

    let suffix = format!(" ({})", ig);
    let full = format!("{}{}", nick, suffix);

    if full.chars().count() <= MAX {
        return full;
    }

    // Try shrinking the nickname to make room for the suffix.
    let suffix_len = suffix.chars().count();
    if suffix_len < MAX {
        let nick_budget = MAX - suffix_len;
        let short_nick = truncate_nickname(nick, nick_budget);
        if !short_nick.is_empty() {
            return format!("{}{}", short_nick, suffix);
        }
    }

    // Fallback: the suffix alone would overflow — just truncate everything.
    truncate_nickname(&full, MAX)
}

/// Resolve the Discord user ID from the form JSON.
///
/// Checks (in order of reliability):
///  1. `discord_user_id` — explicit numeric ID saved at submission time
///  2. `discord_username` — stored as `<@id>` mention; extract the ID
///
/// Returns `None` if neither field yields a usable ID.
fn resolve_discord_user_id(form_data: &serde_json::Value) -> Option<u64> {
    // Preferred: explicit numeric ID column.
    if let Some(id) = form_data.get("discord_user_id").and_then(|v| v.as_i64()) {
        if id > 0 {
            return Some(id as u64);
        }
    }
    // Fallback: parse from stored discord_username (may be `<@id>` or bare id).
    if let Some(s) = form_data.get("discord_username").and_then(|v| v.as_str()) {
        return crate::validation::text::parse_discord_id(s);
    }
    None
}

pub async fn assign_player_role_after_recruitment(
    ctx: &Context,
    data: &Data,
    form_data: &serde_json::Value,
    form_id: i64,
    staff_guild_id: GuildId,
) -> Result<RoleAssignResult, BotError> {
    // ── 1. Load guild config ────────────────────────────────────────────────
    let Some(config) = guild::get_guild_config(&data.pool, staff_guild_id.get()).await? else {
        let err = "missing guild config".to_string();
        tracing::warn!(form_id, %err, "role assign skipped: no guild config");
        return Ok(RoleAssignResult { role_assigned: false, nick_set: false, role_error: Some(err), nick_error: None });
    };

    let (Some(community_guild_raw), Some(player_role_raw)) =
        (config.community_guild_id, config.player_role_id)
    else {
        let err = "community_guild_id or player_role_id not configured".to_string();
        tracing::warn!(form_id, %err, "role assign skipped");
        return Ok(RoleAssignResult { role_assigned: false, nick_set: false, role_error: Some(err), nick_error: None });
    };
    let community_guild_id = community_guild_raw as u64;
    let player_role_id = player_role_raw as u64;

    // ── 2. Resolve the Discord user ─────────────────────────────────────────
    let Some(discord_user_id) = resolve_discord_user_id(form_data) else {
        let err = "no discord user ID available (discord_username was plain text or omitted)".to_string();
        tracing::warn!(form_id, %err, "role assign skipped");
        // Log to audit so staff can correct the form and manually assign.
        let _ = audit::insert_audit_log(
            &data.pool,
            0,
            "role_assign_skipped",
            Some("recruitment"),
            Some(&form_id.to_string()),
            Some(serde_json::json!({ "reason": err })),
        ).await;
        return Ok(RoleAssignResult { role_assigned: false, nick_set: false, role_error: Some(err), nick_error: None });
    };

    // ── 3. Fetch the guild member ────────────────────────────────────────────
    let guild = GuildId::new(community_guild_id);
    let member_result = guild.member(ctx.http.clone(), UserId::new(discord_user_id)).await;
    let mut member = match member_result {
        Ok(m) => m,
        Err(e) => {
            let err = format!("could not fetch member {discord_user_id} in guild {community_guild_id}: {e}");
            tracing::warn!(form_id, %err, "role assign failed: member not found");
            let _ = audit::insert_audit_log(
                &data.pool,
                0,
                "role_assign_failed",
                Some("recruitment"),
                Some(&form_id.to_string()),
                Some(serde_json::json!({ "reason": err, "discord_user_id": discord_user_id })),
            ).await;
            return Ok(RoleAssignResult { role_assigned: false, nick_set: false, role_error: Some(err), nick_error: None });
        }
    };

    let mut result = RoleAssignResult {
        role_assigned: false,
        nick_set: false,
        role_error: None,
        nick_error: None,
    };

    // ── 4. Assign player role ────────────────────────────────────────────────
    let role_id = RoleId::new(player_role_id);
    match member.add_role(ctx.http.clone(), role_id).await {
        Ok(_) => {
            result.role_assigned = true;
            tracing::info!(form_id, discord_user_id, player_role_id, "player role assigned");
        }
        Err(e) => {
            let err = e.to_string();
            tracing::warn!(form_id, discord_user_id, player_role_id, %err, "failed to assign player role");
            result.role_error = Some(err.clone());
            let _ = audit::insert_audit_log(
                &data.pool,
                0,
                "role_assign_error",
                Some("recruitment"),
                Some(&form_id.to_string()),
                Some(serde_json::json!({ "reason": err, "discord_user_id": discord_user_id })),
            ).await;
        }
    }

    // ── 5. Set nickname ──────────────────────────────────────────────────────
    let nickname = form_data.get("nickname").and_then(|v| v.as_str()).unwrap_or("").trim();
    let ingame = form_data.get("ingame_username").and_then(|v| v.as_str()).unwrap_or("").trim();

    if nickname.is_empty() {
        result.nick_error = Some("nickname field is empty, skipping".to_string());
    } else {
        let desired = build_nickname(nickname, ingame);
        match member.edit(ctx.http.clone(), EditMember::new().nickname(desired.clone())).await {
            Ok(_) => {
                result.nick_set = true;
                tracing::info!(form_id, discord_user_id, %desired, "nickname set");
            }
            Err(e) => {
                let err = e.to_string();
                tracing::warn!(form_id, discord_user_id, %desired, %err, "failed to set nickname");
                result.nick_error = Some(err.clone());
                let _ = audit::insert_audit_log(
                    &data.pool,
                    0,
                    "nick_assign_error",
                    Some("recruitment"),
                    Some(&form_id.to_string()),
                    Some(serde_json::json!({
                        "reason": err,
                        "discord_user_id": discord_user_id,
                        "desired_nick": desired,
                    })),
                ).await;
            }
        }
    }

    // ── 6. Audit success ─────────────────────────────────────────────────────
    let _ = audit::insert_audit_log(
        &data.pool,
        discord_user_id,
        "role_nick_assigned",
        Some("recruitment"),
        Some(&form_id.to_string()),
        Some(serde_json::json!({
            "role_assigned": result.role_assigned,
            "nick_set": result.nick_set,
            "role_error": result.role_error,
            "nick_error": result.nick_error,
        })),
    ).await;

    Ok(result)
}
