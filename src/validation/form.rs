use super::{numeric::*, text::*};

#[derive(Debug, Clone)]
pub struct ValidatedRecruitment {
    pub ingame_username: String,
    pub nickname: String,
    pub discord_username: Option<String>,
    pub age: Option<String>,
    pub plots: i64,
    pub referred_by: Option<String>,
}

impl ValidatedRecruitment {
    pub fn validate(
        ingame_username: &str,
        nickname: &str,
        discord_username: Option<&str>,
        age: Option<&str>,
        plots: i64,
        referred_by: Option<&str>,
    ) -> Result<Self, Vec<String>> {
        let mut errs = Vec::new();
        let ingame_username = validate_minecraft_username(ingame_username).map_err(|e| { errs.push(e); }).ok();
        let nickname = validate_text(nickname, "nickname", 1, 32).map_err(|e| errs.push(e)).ok();
        let plots = validate_i64(plots, "plots", 0, 10000).map_err(|e| errs.push(e)).ok();
        let discord_username = discord_username.map(|v| sanitize_input(v)).filter(|v| !v.is_empty());
        let age = age.map(|v| sanitize_input(v)).filter(|v| !v.is_empty());
        let referred_by = referred_by.map(|v| sanitize_input(v)).filter(|v| !v.is_empty());
        match (ingame_username, nickname, plots) {
            (Some(ingame_username), Some(nickname), Some(plots)) if errs.is_empty() => Ok(Self {
                ingame_username,
                nickname,
                discord_username,
                age,
                plots,
                referred_by,
            }),
            _ => Err(errs),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedProgressReport {
    pub project_name: String,
    pub project_type: String,
    pub time_spent: String,
    pub note: Option<String>,
    pub helper_mentions: Option<String>,
}

impl ValidatedProgressReport {
    pub fn validate(project_name: &str, project_type: &str, time_spent: &str, note: Option<&str>, helper_mentions: Option<&str>) -> Result<Self, Vec<String>> {
        let mut errs = Vec::new();
        let project_name = validate_text(project_name, "project_name", 1, 200).map_err(|e| errs.push(e)).ok();
        let project_type = sanitize_input(project_type);
        if !matches!(project_type.as_str(), "complex" | "roads" | "plots" | "general") {
            errs.push("project_type must be complex, roads, plots, or general".to_string());
        }
        let time_spent = validate_text(time_spent, "time_spent", 1, 100).map_err(|e| errs.push(e)).ok();
        let note = note.map(sanitize_multiline_input).filter(|v| !v.is_empty());
        let helper_mentions = helper_mentions.map(sanitize_input).filter(|v| !v.is_empty());
        match (project_name, time_spent) {
            (Some(project_name), Some(time_spent)) if errs.is_empty() => Ok(Self { project_name, project_type, time_spent, note, helper_mentions }),
            _ => Err(errs),
        }
    }
}

macro_rules! simple_struct {
    ($name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Debug, Clone)]
        pub struct $name { $(pub $field : $ty),* }
    };
}

simple_struct!(ValidatedInvoice {
    buyer_nickname: String,
    buyer_ingame: String,
    purchase_type: String,
    amount_deposited: f64,
    num_plots: Option<i64>,
    total_plots: Option<i64>,
    banner_color: Option<String>,
    shop_number: Option<String>,
    house_number: Option<i64>,
});

simple_struct!(ValidatedMallShop {
    ingame_name: String,
    discord_nickname: Option<String>,
    amount_of_shops: i64,
    total_amount: f64,
    payment_frequency: String,
    paid_periods: i64,
    banner_color: Option<String>,
    shop_number: Option<String>,
    notes: Option<String>,
});

simple_struct!(ValidatedSupplier {
    supplied_item: String,
    quantity: i64,
    difficulty_to_obtain: String,
    time_spent: String,
});

simple_struct!(ValidatedDemolitionReport {
    ingame_username: String,
    removal_status: String,
    stashed_items: bool,
    plot_count: Option<i64>,
    reason: Option<String>,
});

simple_struct!(ValidatedDemolitionRequest {
    ingame_username: String,
    reason: String,
    priority: String,
});

simple_struct!(ValidatedEvictionReport {
    ingame_owner: String,
    items_stored: bool,
    inactivity_days: Option<i64>,
    inactivity_period: String,
    eviction_reason: String,
});

simple_struct!(ValidatedScrollCompletion {
    scroll_type: String,
    items_stored: bool,
});
