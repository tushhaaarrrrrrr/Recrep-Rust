use once_cell::sync::Lazy;
use regex::Regex;

static MINECRAFT_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^[a-zA-Z0-9_]{3,16}$").unwrap());
static CONTROL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[\u{0000}-\u{0008}\u{000B}\u{000C}\u{000E}-\u{001F}\u{007F}\u{200B}\u{200C}\u{200D}\u{FEFF}]").unwrap());
static MULTI_WS_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[ \t\r\f\v]+\n?").unwrap());
static MULTI_NL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\n{3,}").unwrap());
static MENTION_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"<@!?(\d+)>").unwrap());
/// Bare snowflake: 17–20 digit string (Discord IDs are currently 17–19 digits,
/// 20 gives headroom for the future).
static SNOWFLAKE_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\d{17,20}$").unwrap());

/// Parse a Discord user ID from any of the three common forms a user might type:
///
/// * `<@123456789012345678>`  — mention with brackets
/// * `<@!123456789012345678>` — legacy member mention
/// * `@SomeUsername`          — @-prefixed display name (returns `None` — no ID)
/// * `123456789012345678`      — bare snowflake string
///
/// Returns `Some(id)` when a numeric ID can be extracted, `None` otherwise.
pub fn parse_discord_id(input: &str) -> Option<u64> {
    let trimmed = input.trim();
    // Case 1: mention syntax  <@id>  or  <@!id>
    if let Some(cap) = MENTION_RE.captures(trimmed) {
        return cap.get(1)?.as_str().parse::<u64>().ok();
    }
    // Case 2: bare snowflake (possibly prefixed with @)
    let stripped = trimmed.trim_start_matches('@');
    if SNOWFLAKE_RE.is_match(stripped) {
        return stripped.parse::<u64>().ok();
    }
    // Case 3: plain @Username or arbitrary text — no numeric ID available
    None
}

/// Build the canonical display form for `discord_username` storage.
///
/// * If a numeric ID was extracted, stores `<@id>` so Discord renders it as a
///   mention in embeds.
/// * Otherwise stores the sanitized raw input (plain username text).
pub fn normalize_discord_username(input: &str) -> (Option<u64>, String) {
    let sanitized = sanitize_input(input);
    if sanitized.is_empty() {
        return (None, String::new());
    }
    if let Some(id) = parse_discord_id(&sanitized) {
        (Some(id), format!("<@{id}>"))
    } else {
        // Plain username text — strip a leading @ so it doesn't look like a
        // broken mention, then store as-is.
        let display = sanitized.trim_start_matches('@').trim().to_string();
        (None, display)
    }
}

pub fn validate_text(value: &str, field: &str, min: usize, max: usize) -> Result<String, String> {
    let trimmed = sanitize_input(value);
    if trimmed.len() < min {
        return Err(format!("{field} must be at least {min} characters"));
    }
    if trimmed.len() > max {
        return Err(format!("{field} must be at most {max} characters"));
    }
    Ok(trimmed)
}

pub fn validate_minecraft_username(value: &str) -> Result<String, String> {
    let trimmed = value.trim().to_string();
    if MINECRAFT_RE.is_match(&trimmed) {
        Ok(trimmed)
    } else {
        Err("Minecraft username must be 3-16 characters using letters, numbers, or underscores".into())
    }
}

pub fn sanitize_input(value: &str) -> String {
    sanitize_with_newlines(value, false)
}

pub fn sanitize_multiline_input(value: &str) -> String {
    sanitize_with_newlines(value, true)
}

fn sanitize_with_newlines(value: &str, allow_newlines: bool) -> String {
    let mut s = value.replace('\r', "\n");
    s = CONTROL_RE.replace_all(&s, "").into_owned();
    if allow_newlines {
        let lines: Vec<String> = s
            .lines()
            .map(|line| MULTI_WS_RE.replace_all(line.trim(), " ").trim().to_string())
            .filter(|line| !line.is_empty())
            .collect();
        let mut joined = lines.join("\n");
        while joined.contains("\n\n\n") {
            joined = joined.replace("\n\n\n", "\n\n");
        }
        joined.trim().to_string()
    } else {
        s = s.replace('\n', " ");
        s = MULTI_WS_RE.replace_all(&s, " ").into_owned();
        s = MULTI_NL_RE.replace_all(&s, "\n\n").into_owned();
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

pub fn parse_discord_mention_ids(input: &str) -> Vec<u64> {
    MENTION_RE
        .captures_iter(input)
        .filter_map(|cap| cap.get(1).and_then(|m| m.as_str().parse::<u64>().ok()))
        .collect()
}
