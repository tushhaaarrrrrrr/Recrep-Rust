pub mod approval;
pub mod denial;
pub mod leaderboard;
pub mod log;
pub mod report;
pub mod stats;
pub mod submission;

use serenity::builder::{CreateEmbed, CreateEmbedFooter};

// Discord embed field limits
const MAX_DETAIL_FIELDS: usize = 3;
const MAX_FIELD_CHARS: usize = 900;

// ── Colour palette ──────────────────────────────────────────────────────────
// Cohesive dark-theme palette used across all embeds.  Every colour passes
// Discord's renderer at 100% contrast on the dark sidebar.
pub mod palette {
    pub const BLURPLE:    u32 = 0x5865F2; // submission / pending
    pub const MINT:       u32 = 0x23D18B; // approved
    pub const CRIMSON:    u32 = 0xED4245; // denied
    pub const AMBER:      u32 = 0xFEE75C; // held
    pub const STEEL:      u32 = 0x4A90D9; // stats / info
    pub const GOLD:       u32 = 0xFFD700; // leaderboard
    pub const SLATE:      u32 = 0x36393F; // neutral / log
}

// ── Shared helpers ──────────────────────────────────────────────────────────

fn truncate_to_chars(input: &str, max_chars: usize) -> String {
    if input.chars().count() <= max_chars {
        return input.to_string();
    }
    let mut out = String::with_capacity(max_chars + 4);
    for ch in input.chars().take(max_chars.saturating_sub(1)) {
        out.push(ch);
    }
    out.push('…');
    out
}

fn is_system_field(key: &str) -> bool {
    matches!(
        key,
        "submitted_by"
            | "submitter_display"
            | "submitted_at"
            | "status"
            | "approved_by"
            | "approved_at"
            | "denied_by"
            | "denied_at"
            | "denial_reason"
            | "held_by"
            | "held_at"
            | "hold_note"
            | "approval_message_id"
            | "confirmation_msg_id"
            | "confirmation_channel_id"
            | "resend_confirmation_msg_id"
            | "resend_confirmation_channel_id"
            | "thread_message_id"
            | "edit_count"
            | "last_edited_by"
            | "last_edited_at"
            | "id"
    )
}

pub fn pretty_key(key: &str) -> String {
    match key {
        "ingame_username"      => return "IGN".into(),
        "ingame_name"          => return "IGN".into(),
        "ingame_owner"         => return "IGN (Owner)".into(),
        "discord_username"     => return "Discord Username".into(),
        "discord_nickname"     => return "Discord Nickname".into(),
        "num_plots"            => return "Plot Count".into(),
        "total_plots"          => return "Total Plots".into(),
        "amount_of_shops"      => return "Shop Count".into(),
        "total_amount"         => return "Total Amount".into(),
        "paid_periods"         => return "Periods Paid".into(),
        "payment_frequency"    => return "Payment Frequency".into(),
        "hours_parsed"         => return "Hours".into(),
        "helper_mentions"      => return "Helpers".into(),
        "helper_ids"           => return "Helper IDs".into(),
        "time_spent"           => return "Time Spent".into(),
        "scroll_type"          => return "Scroll Type".into(),
        "items_stored"         => return "Items Stored".into(),
        "inactivity_days"      => return "Inactive Days".into(),
        "inactivity_period"    => return "Inactive Period".into(),
        "eviction_reason"      => return "Eviction Reason".into(),
        "removal_status"       => return "Removal Status".into(),
        "stashed_items"        => return "Stashed Items".into(),
        "plot_count"           => return "Plot Count".into(),
        "project_type"         => return "Project Type".into(),
        "project_name"         => return "Project Name".into(),
        "difficulty_to_obtain" => return "Difficulty".into(),
        "supplied_item"        => return "Item Supplied".into(),
        "buyer_nickname"       => return "Buyer (Nickname)".into(),
        "buyer_ingame"         => return "Buyer (IGN)".into(),
        "purchase_type"        => return "Purchase Type".into(),
        "amount_deposited"     => return "Amount Deposited".into(),
        "seller_display"       => return "Seller".into(),
        "banner_color"         => return "Banner Colour".into(),
        "shop_number"          => return "Shop #".into(),
        "house_number"         => return "House #".into(),
        "referred_by"          => return "Referred By".into(),
        _ => {}
    }
    key.split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first
                    .to_uppercase()
                    .chain(chars.flat_map(|c| c.to_lowercase()))
                    .collect::<String>(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Extract screenshot URLs from either the legacy CSV field or the newer JSON array.
pub fn parse_screenshot_urls(value: &serde_json::Value) -> Vec<String> {
    match value.get("screenshot_urls") {
        Some(serde_json::Value::String(s)) => s
            .split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        Some(serde_json::Value::Array(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

/// Format a single JSON value for display; returns `None` when the value is
/// semantically absent (null, empty string, the literal string "null").
fn format_value_opt(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::Null => None,
        serde_json::Value::String(s) => {
            let t = s.trim();
            if t.is_empty() || t.eq_ignore_ascii_case("null") {
                None
            } else {
                Some(t.to_string())
            }
        }
        serde_json::Value::Bool(true)  => Some("Yes".into()),
        serde_json::Value::Bool(false) => Some("No".into()),
        serde_json::Value::Number(n)   => Some(n.to_string()),
        serde_json::Value::Array(values) => {
            let items: Vec<String> = values.iter().filter_map(format_value_opt).collect();
            if items.is_empty() { None } else { Some(items.join(", ")) }
        }
        serde_json::Value::Object(_) => {
            let s = serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string());
            if s.is_empty() { None } else { Some(s) }
        }
    }
}

/// Pack lines into chunks that respect Discord's per-field character limit.
fn chunk_lines(lines: &[String], max_len: usize) -> Vec<String> {
    let mut chunks: Vec<String> = Vec::new();
    let mut current = String::new();

    for line in lines {
        let line_chars = line.chars().count();

        if line_chars > max_len {
            if !current.is_empty() {
                chunks.push(std::mem::take(&mut current));
            }
            let chars: Vec<char> = line.chars().collect();
            for part in chars.chunks(max_len) {
                chunks.push(part.iter().collect());
            }
            continue;
        }

        let addition = if current.is_empty() { line_chars } else { line_chars + 1 };
        if !current.is_empty() && current.chars().count() + addition > max_len {
            chunks.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(line);
    }

    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

/// Parse an ISO-8601 / Postgres timestamp into a Discord `<t:UNIX:f>` token,
/// falling back to the raw string on any parse failure.
pub fn format_discord_timestamp(s: &str) -> String {
    if let Ok(dt) =
        time::OffsetDateTime::parse(s, &time::format_description::well_known::Rfc3339)
    {
        return format!("<t:{}:f>", dt.unix_timestamp());
    }
    if let Ok(dt) = time::PrimitiveDateTime::parse(
        s,
        time::macros::format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]"),
    ) {
        return format!("<t:{}:f>", dt.assume_utc().unix_timestamp());
    }
    s.to_string()
}

/// Render all non-system fields from a stored form into a compact embed layout,
/// silently skipping fields that were never submitted (null / empty).
pub fn add_form_details_fields(
    mut embed: CreateEmbed,
    data: &serde_json::Value,
) -> CreateEmbed {
    let Some(obj) = data.as_object() else {
        return embed;
    };

    let mut lines = Vec::new();
    for (key, value) in obj {
        if is_system_field(key) || key == "screenshot_urls" {
            continue;
        }
        let Some(formatted) = format_value_opt(value) else {
            continue;
        };
        lines.push(format!("**{}:** {}", pretty_key(key), formatted));
    }

    if lines.is_empty() {
        return embed;
    }

    let chunks = chunk_lines(&lines, MAX_FIELD_CHARS);
    for (idx, chunk) in chunks.iter().take(MAX_DETAIL_FIELDS).enumerate() {
        let title = if idx == 0 {
            "Details".to_string()
        } else {
            format!("Details ({})", idx + 1)
        };
        embed = embed.field(title, truncate_to_chars(chunk, MAX_FIELD_CHARS), false);
    }

    // Overflow guard — truncate rather than silently drop.
    if chunks.len() > MAX_DETAIL_FIELDS {
        let remaining = chunks[MAX_DETAIL_FIELDS..]
            .iter()
            .cloned()
            .collect::<Vec<_>>()
            .join("\n");
        if !remaining.is_empty() {
            embed = embed.field(
                "Details (continued)",
                truncate_to_chars(&remaining, MAX_FIELD_CHARS),
                false,
            );
        }
    }

    embed
}

/// Attach the first screenshot as embed preview image; list the rest as
/// clickable markdown links in a single compact field.
pub fn attach_screenshots(
    mut embed: CreateEmbed,
    urls: &[String],
) -> CreateEmbed {
    if urls.is_empty() {
        return embed;
    }
    embed = embed.image(urls[0].clone());

    let links: Vec<String> = urls
        .iter()
        .enumerate()
        .map(|(i, url)| format!("[Screenshot {}]({})", i + 1, url))
        .collect();

    let label = if urls.len() == 1 {
        "Screenshot".to_string()
    } else {
        format!("Screenshots ({})", urls.len())
    };

    embed.field(label, links.join("\n"), false)
}

/// Shared base embed: title, brand colour, and footer ID.
pub fn base_form_embed(
    title: impl Into<String>,
    color: u32,
    footer: impl Into<String>,
) -> CreateEmbed {
    CreateEmbed::new()
        .title(title)
        .color(color)
        .footer(CreateEmbedFooter::new(footer))
}
