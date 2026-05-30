use crate::{
    db::guild,
    models::{payment::{CategoryTotals, ReportBundle, ReportRecord}, FormTable},
    services::{payment_calc::{self, BonusConfig, render_html}, storage},
    BotError,
};
use indexmap::IndexMap;
use serde_json::{Map, Value};
use serenity::builder::CreateMessage;
use std::collections::HashMap;
use time::{Date, Month, OffsetDateTime};

fn month_number(month: Month) -> u8 {
    match month {
        Month::January => 1,
        Month::February => 2,
        Month::March => 3,
        Month::April => 4,
        Month::May => 5,
        Month::June => 6,
        Month::July => 7,
        Month::August => 8,
        Month::September => 9,
        Month::October => 10,
        Month::November => 11,
        Month::December => 12,
    }
}

fn parse_month_label(month: &str) -> Result<(String, Date, Date), BotError> {
    let mut parts = month.split('-');
    let year: i32 = parts
        .next()
        .ok_or_else(|| BotError::ParseError("month must be YYYY-MM".into()))?
        .parse()
        .map_err(|_| BotError::ParseError("month must be YYYY-MM".into()))?;
    let month_num: u8 = parts
        .next()
        .ok_or_else(|| BotError::ParseError("month must be YYYY-MM".into()))?
        .parse()
        .map_err(|_| BotError::ParseError("month must be YYYY-MM".into()))?;
    if parts.next().is_some() {
        return Err(BotError::ParseError("month must be YYYY-MM".into()));
    }
    let month = Month::try_from(month_num).map_err(|_| BotError::ParseError("month must be YYYY-MM".into()))?;
    let start = Date::from_calendar_date(year, month, 1).map_err(|_| BotError::ParseError("invalid month".into()))?;
    let (next_year, next_month) = if month == Month::December {
        (year + 1, Month::January)
    } else {
        (year, Month::try_from(month_number(month) + 1).map_err(|_| BotError::ParseError("invalid month".into()))?)
    };
    let end = Date::from_calendar_date(next_year, next_month, 1).map_err(|_| BotError::ParseError("invalid month".into()))?;
    let label = format!("{:04}-{:02}", start.year(), month_number(month));
    Ok((label, start, end))
}

async fn load_bonus_config(pool: &sqlx::PgPool, guild_id: u64) -> Result<BonusConfig, BotError> {
    let rows: Vec<(String, Value)> = sqlx::query_as("SELECT key, value_json FROM bonus_config WHERE guild_id = $1")
        .bind(guild_id as i64)
        .fetch_all(pool)
        .await?;
    let mut map = Map::new();
    for (k, v) in rows {
        map.insert(k, v);
    }
    Ok(serde_json::from_value(Value::Object(map)).unwrap_or_default())
}

async fn staff_name(pool: &sqlx::PgPool, staff_id: i64) -> Result<String, BotError> {
    let display: Option<String> = sqlx::query_scalar("SELECT display_name FROM staff_member WHERE discord_id = $1")
        .bind(staff_id)
        .fetch_optional(pool)
        .await?;
    Ok(display.unwrap_or_else(|| format!("<@{}>", staff_id)))
}

async fn fetch_rows(
    pool: &sqlx::PgPool,
    table: FormTable,
    start: Date,
    end: Date,
) -> Result<Vec<(i64, Option<i64>, Option<OffsetDateTime>, OffsetDateTime, Value)>, BotError> {
    let sql = format!(
        "SELECT submitted_by, approved_by, approved_at, submitted_at, to_jsonb(t) FROM {} t WHERE status = 'approved' AND submitted_at >= $1::date AND submitted_at < $2::date ORDER BY COALESCE(approved_at, submitted_at), id",
        table.table_name()
    );
    let rows = sqlx::query_as::<_, (i64, Option<i64>, Option<OffsetDateTime>, OffsetDateTime, Value)>(&sql)
        .bind(start)
        .bind(end)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

fn screenshots_from_json(value: &Value) -> Vec<String> {
    value
        .get("screenshot_urls")
        .and_then(|v| v.as_str())
        .map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect())
        .unwrap_or_default()
}

fn add_record(
    records: &mut Vec<ReportRecord>,
    cat_totals: &mut IndexMap<String, CategoryTotals>,
    category: &str,
    staff_id: i64,
    staff_name: String,
    record_id: String,
    submitted_at: OffsetDateTime,
    fields: IndexMap<String, String>,
    auto_pay: i64,
    final_pay: i64,
    screenshots: Vec<String>,
) {
    records.push(ReportRecord {
        category: category.to_string(),
        staff_id,
        staff_name,
        record_id,
        submitted_at,
        fields,
        auto_pay,
        final_pay,
        is_individual: true,
        screenshots,
    });
    let entry = cat_totals.entry(category.to_string()).or_insert(CategoryTotals { auto_pay: 0, final_pay: 0, count: 0 });
    entry.auto_pay += auto_pay;
    entry.final_pay += final_pay;
    entry.count += 1;
}

fn fmt_coins(n: i64) -> String {
    let s = n.to_string();
    let (sign, digits) = if s.starts_with('-') { ("-", &s[1..]) } else { ("", s.as_str()) };
    let formatted = digits.as_bytes().rchunks(3).rev()
        .map(|c| std::str::from_utf8(c).unwrap_or(""))
        .collect::<Vec<_>>().join(",");
    format!("{sign}{formatted}")
}

/// Generate comprehensive payment settlement reports for a specified month with breakdown analysis.
#[poise::command(slash_command)]
pub async fn payment_report(ctx: crate::Context<'_>, month: String, skip_empty: Option<bool>) -> Result<(), BotError> {
    ctx.defer_ephemeral().await?;
    crate::commands::common::ensure_level(ctx.data(), ctx.author().id.get(), 5).await?;

    let (month_label, start, end) = parse_month_label(&month)?;
    let guild_id = ctx.guild_id().ok_or_else(|| BotError::Config("this command must be used in a guild".into()))?;
    let bonus = load_bonus_config(&ctx.data().pool, guild_id.get()).await?;

    let mut staff_map: HashMap<i64, String> = HashMap::new();
    let mut records = Vec::new();
    let mut cat_totals = IndexMap::new();
    let mut total_screenshots = 0usize;

    let tables = [
        (FormTable::Recruitment, "Recruitment"),
        (FormTable::ProgressReport, "Progress Report"),
        (FormTable::PurchaseInvoice, "Purchase Invoice"),
        (FormTable::MallShop, "Mall Shop"),
        (FormTable::Supplier, "Supplier"),
        (FormTable::DemolitionReport, "Demolition Report"),
        (FormTable::DemolitionRequest, "Demolition Request"),
        (FormTable::EvictionReport, "Eviction Report"),
        (FormTable::ScrollCompletion, "Scroll Completion"),
    ];

    for (table, label) in tables {
        let rows = fetch_rows(&ctx.data().pool, table, start, end).await?;
        if skip_empty.unwrap_or(false) && rows.is_empty() {
            continue;
        }

        let row_count = rows.len() as i64;
        let milestone_bonus = if table == FormTable::Recruitment {
            payment_calc::recruitment_milestone_bonus(row_count, &month_label, &bonus)
        } else {
            0
        };

        for (index, (submitted_by, approved_by, approved_at, submitted_at, data)) in rows.into_iter().enumerate() {
            let submitted_name = if let Some(name) = staff_map.get(&submitted_by) {
                name.clone()
            } else {
                let name = staff_name(&ctx.data().pool, submitted_by).await?;
                staff_map.insert(submitted_by, name.clone());
                name
            };
            let submitted_time = approved_at.unwrap_or(submitted_at);
            let screenshots = screenshots_from_json(&data);
            total_screenshots += screenshots.len();

            let mut fields = IndexMap::new();
            let (auto_pay, final_pay) = match table {
                FormTable::Recruitment => {
                    fields.insert("ingame_username".into(), data.get("ingame_username").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    fields.insert("plots".into(), data.get("plots").map(|v| v.to_string()).unwrap_or_default());
                    fields.insert("nickname".into(), data.get("nickname").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    let auto = payment_calc::recruitment_rate(row_count, &bonus);
                    let final_pay = auto + if index == 0 { milestone_bonus } else { 0 };
                    (auto, final_pay)
                }
                FormTable::ProgressReport => {
                    let project_type = data.get("project_type").and_then(|v| v.as_str()).unwrap_or("general");
                    let hours = data.get("hours_parsed").and_then(|v| v.as_f64()).unwrap_or_else(|| payment_calc::parse_hours(data.get("time_spent").and_then(|v| v.as_str()).unwrap_or("0")));
                    fields.insert("project_name".into(), data.get("project_name").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    fields.insert("project_type".into(), project_type.to_string());
                    fields.insert("hours".into(), format!("{hours:.2}"));
                    let base = payment_calc::building_rate(project_type, &bonus) as f64;
                    let auto = (base * payment_calc::building_complexity_multiplier(hours)).round() as i64;
                    (auto, auto)
                }
                FormTable::PurchaseInvoice => {
                    let amount = data.get("amount_deposited").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let rate = payment_calc::invoice_commission_rate(row_count, &bonus);
                    fields.insert("buyer_ingame".into(), data.get("buyer_ingame").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    fields.insert("amount_deposited".into(), format!("{amount:.2}"));
                    fields.insert("commission_rate".into(), format!("{:.2}%", rate * 100.0));
                    let auto = (amount * rate).round() as i64;
                    (auto, auto)
                }
                FormTable::MallShop => {
                    let total_amount = data.get("total_amount").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    fields.insert("ingame_name".into(), data.get("ingame_name").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    fields.insert("amount_of_shops".into(), data.get("amount_of_shops").map(|v| v.to_string()).unwrap_or_default());
                    fields.insert("paid_periods".into(), data.get("paid_periods").map(|v| v.to_string()).unwrap_or_default());
                    let auto = total_amount.round() as i64;
                    (auto, auto)
                }
                FormTable::Supplier => {
                    fields.insert("supplied_item".into(), data.get("supplied_item").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    fields.insert("quantity".into(), data.get("quantity").map(|v| v.to_string()).unwrap_or_default());
                    (5_000, 5_000)
                }
                FormTable::DemolitionReport => {
                    fields.insert("ingame_username".into(), data.get("ingame_username").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    fields.insert("plot_count".into(), data.get("plot_count").map(|v| v.to_string()).unwrap_or_default());
                    let auto = payment_calc::demolition_rate(&bonus);
                    (auto, auto)
                }
                FormTable::DemolitionRequest => {
                    fields.insert("ingame_username".into(), data.get("ingame_username").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    fields.insert("priority".into(), data.get("priority").and_then(|v| v.as_str()).unwrap_or("normal").to_string());
                    (1_000, 1_000)
                }
                FormTable::EvictionReport => {
                    fields.insert("ingame_owner".into(), data.get("ingame_owner").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    fields.insert("inactivity_period".into(), data.get("inactivity_period").and_then(|v| v.as_str()).unwrap_or("").to_string());
                    let auto = payment_calc::eviction_rate(&bonus);
                    (auto, auto)
                }
                FormTable::ScrollCompletion => {
                    let scroll_type = data.get("scroll_type").and_then(|v| v.as_str()).unwrap_or("common");
                    fields.insert("scroll_type".into(), scroll_type.to_string());
                    fields.insert("items_stored".into(), data.get("items_stored").map(|v| v.to_string()).unwrap_or_default());
                    let auto = payment_calc::scroll_rate(scroll_type, &bonus);
                    (auto, auto)
                }
            };

            let record_id = table.display_id(data.get("id").and_then(|v| v.as_i64()).unwrap_or_default());
            add_record(
                &mut records,
                &mut cat_totals,
                label,
                submitted_by,
                submitted_name,
                record_id,
                submitted_time,
                fields,
                auto_pay,
                final_pay,
                screenshots,
            );

            if let Some(approved_by) = approved_by {
                let approver_name = if let Some(name) = staff_map.get(&approved_by) {
                    name.clone()
                } else {
                    let name = staff_name(&ctx.data().pool, approved_by).await?;
                    staff_map.insert(approved_by, name.clone());
                    name
                };
                let mut approval_fields = IndexMap::new();
                approval_fields.insert("approved_by".into(), approved_by.to_string());
                add_record(
                    &mut records,
                    &mut cat_totals,
                    &format!("{} Approval", label),
                    approved_by,
                    approver_name,
                    format!("{}_approval", table.prefix()),
                    submitted_time,
                    approval_fields,
                    1,
                    1,
                    Vec::new(),
                );
            }
        }
    }

    let total_records = records.len();
    let grand_auto = records.iter().map(|r| r.auto_pay).sum();
    let grand_final = records.iter().map(|r| r.final_pay).sum();

    let bundle = ReportBundle {
        month_label: month_label.clone(),
        start,
        end,
        staff_map,
        active_staff: Vec::new(),
        records,
        total_records,
        total_screenshots,
        grand_auto,
        grand_final,
        cat_totals,
    };

    let html = render_html(&bundle);
    let key = format!("reports/{}/payment-report.html", bundle.month_label);
    let url = storage::upload_html_report(&ctx.data().s3_client, &ctx.data().config, &key, &html).await?;

    if let Some(conf) = guild::get_guild_config(&ctx.data().pool, guild_id.get()).await? {
        if let Some(ch) = conf.approval_channel_id {
            let embed = crate::embeds::report::build_report_embed(
                    &bundle.month_label,
                    bundle.total_records,
                    bundle.grand_final,
                )
                .field("Auto Pay",  fmt_coins(bundle.grand_auto),  true)
                .field("Bonus",     fmt_coins(bundle.grand_final - bundle.grand_auto), true)
                .field("📄 Report", format!("[View full report]({})", url), false);
            let _ = serenity::all::ChannelId::new(ch as u64)
                .send_message(ctx.http(), CreateMessage::new().embed(embed))
                .await;
        }
    }

    let _ = ctx.author().direct_message(ctx.http(), CreateMessage::new().content(format!("Your payment report for {} is ready: {}", bundle.month_label, url))).await;
    ctx.say(format!("Report uploaded for {}.", bundle.month_label)).await?;
    Ok(())
}
