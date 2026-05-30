//! Payment calculation helpers and HTML report renderer.
//!
//! All monetary values are integers (smallest currency unit, e.g. coins).
//! Rate configuration flows from `BonusConfig`, which is stored per-guild in
//! `bonus_config` and falls back to hard-coded defaults.

use crate::models::payment::ReportBundle;
use once_cell::sync::Lazy;
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use time::{Date, Duration, Month};

// ── BonusConfig ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BonusConfig {
    pub recruitment_rate:    Option<i64>,
    pub invoice_base_rate:   Option<f64>,
    pub invoice_rate_step:   Option<f64>,
    pub complex_rate:        Option<i64>,
    pub roads_rate:          Option<i64>,
    pub plots_rate:          Option<i64>,
    pub demolition_rate:     Option<i64>,
    pub eviction_rate:       Option<i64>,
    pub scroll_rates:        Option<HashMap<String, i64>>,
    pub milestone_50:        Option<i64>,
    pub milestone_100:       Option<i64>,
    pub milestone_100_april: Option<i64>,
}

// ── Hour parsing ─────────────────────────────────────────────────────────────

static TIME_RE:  Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(\d+(?:\.\d+)?)\s*(h|hr|hrs|hour|hours|m|min|mins|minute|minutes)").unwrap()
});
static TS_RE:    Lazy<Regex> = Lazy::new(|| Regex::new(r"<t:(\d+):[a-zA-Z]>").unwrap());
static PAREN_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\([^)]*\)").unwrap());

/// Parse a free-form time string ("3h 30m", "2:30 pm to 5pm", "<t:…>") into
/// a decimal hour count.  Returns 0.0 on any parse failure — never panics.
pub fn parse_hours(input: &str) -> f64 {
    let mut s = input.trim().trim_start_matches('~').to_string();
    s = PAREN_RE.replace_all(&s, "").into_owned();

    // "HH:MM am/pm to HH:MM am/pm (IST)" range format
    static RANGE_RE: Lazy<Regex> = Lazy::new(|| {
        Regex::new(
            r"(?i)^\s*(\d{1,2})(?::(\d{2}))?\s*(am|pm)\s*to\s*(\d{1,2})(?::(\d{2}))?\s*(am|pm)(?:\s+\w+)?\s*$",
        )
        .unwrap()
    });
    if let Some(caps) = RANGE_RE.captures(&s) {
        let to_minutes = |h: &str, m: Option<&str>, ap: &str| -> i32 {
            let mut hour: i32 = h.parse().unwrap_or(0);
            let minute: i32 = m.and_then(|x| x.parse().ok()).unwrap_or(0);
            match ap.to_ascii_lowercase().as_str() {
                "pm" if hour != 12 => hour += 12,
                "am" if hour == 12 => hour = 0,
                _ => {}
            }
            hour * 60 + minute
        };
        let start = to_minutes(&caps[1], caps.get(2).map(|m| m.as_str()), &caps[3]);
        let end   = to_minutes(&caps[4], caps.get(5).map(|m| m.as_str()), &caps[6]);
        let delta = if end < start { end + 1440 - start } else { end - start };
        return delta as f64 / 60.0;
    }

    // Discord timestamp pair
    let ts: Vec<_> = TS_RE
        .captures_iter(&s)
        .filter_map(|c| c.get(1)?.as_str().parse::<i64>().ok())
        .collect();
    if ts.len() >= 2 {
        return (ts[1] - ts[0]).max(0) as f64 / 3600.0;
    }

    // "3h", "30m", "1h30m"
    let mut total = 0.0_f64;
    for cap in TIME_RE.captures_iter(&s) {
        let n: f64 = cap[1].parse().unwrap_or(0.0);
        match &cap[2].to_ascii_lowercase()[..] {
            "m" | "min" | "mins" | "minute" | "minutes" => total += n / 60.0,
            _ => total += n,
        }
    }
    if total > 0.0 {
        return total;
    }

    // "3h30m" compact
    static COMPACT_RE: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(?i)(\d+(?:\.\d+)?)h(\d+(?:\.\d+)?)?m?").unwrap());
    if let Some(caps) = COMPACT_RE.captures(&s) {
        let h: f64 = caps[1].parse().unwrap_or(0.0);
        let m: f64 = caps.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0.0);
        return h + (m / 60.0);
    }

    0.0
}

// ── Rate functions ───────────────────────────────────────────────────────────

pub fn recruitment_rate(_count: i64, bonus: &BonusConfig) -> i64 {
    bonus.recruitment_rate.unwrap_or(7_000)
}

pub fn recruitment_milestone_bonus(count: i64, month_label: &str, bonus: &BonusConfig) -> i64 {
    if count >= 100 {
        let is_april = month_label.to_ascii_lowercase().contains("april")
            || month_label.ends_with("-04");
        if is_april {
            bonus.milestone_100_april.unwrap_or(5_000_000)
        } else {
            bonus.milestone_100.unwrap_or(2_000_000)
        }
    } else if count >= 50 {
        bonus.milestone_50.unwrap_or(1_000_000)
    } else {
        0
    }
}

pub fn invoice_commission_rate(count: i64, bonus: &BonusConfig) -> f64 {
    let base = bonus.invoice_base_rate.unwrap_or(0.10);
    let step = bonus.invoice_rate_step.unwrap_or(0.02);
    (base + (count.max(0) / 5) as f64 * step).min(0.20)
}

pub fn building_rate(project_type: &str, bonus: &BonusConfig) -> i64 {
    match project_type {
        "complex" => bonus.complex_rate.unwrap_or(10_000),
        "roads"   => bonus.roads_rate.unwrap_or(8_000),
        "plots"   => bonus.plots_rate.unwrap_or(6_000),
        _         => bonus.plots_rate.or(bonus.roads_rate).unwrap_or(8_000),
    }
}

/// Multiplier applied to the building base rate based on hours spent.
/// Adds 1% per hour — keeps payouts linear for short work, rewarding long builds.
pub fn building_complexity_multiplier(hours: f64) -> f64 {
    1.0 + hours * 0.01
}

pub fn demolition_rate(bonus: &BonusConfig) -> i64 {
    bonus.demolition_rate.unwrap_or(4_000)
}

pub fn eviction_rate(bonus: &BonusConfig) -> i64 {
    bonus.eviction_rate.unwrap_or(2_000)
}

pub fn scroll_rate(scroll_type: &str, bonus: &BonusConfig) -> i64 {
    if let Some(map) = &bonus.scroll_rates {
        if let Some(v) = map.get(scroll_type) {
            return *v;
        }
    }
    match scroll_type {
        "common"    =>  5_000,
        "special"   => 10_000,
        "epic"      => 15_000,
        "mythic"    => 25_000,
        "legendary" => 50_000,
        "mystery"   => 10_000,
        "spawn_egg" => 10_000,
        _           =>  0,
    }
}

// ── Date arithmetic ──────────────────────────────────────────────────────────

pub fn next_due_date(frequency: &str, periods: i32, start: Date) -> Option<Date> {
    let periods = periods.max(1);
    Some(match frequency {
        "daily"   => start + Duration::days(periods as i64),
        "weekly"  => start + Duration::weeks(periods as i64),
        "monthly" => add_months(start, periods),
        "yearly"  => add_months(start, periods * 12),
        _ => return None,
    })
}

pub fn add_months(date: Date, months: i32) -> Date {
    let mut year = date.year();
    let mut month = date.month() as i32;
    let day = date.day();
    let total = month - 1 + months;
    year += total.div_euclid(12);
    month = total.rem_euclid(12) + 1;
    let month = Month::try_from(month as u8).unwrap_or(Month::January);
    let last_day = days_in_month(year, month);
    let day = day.min(last_day);
    Date::from_calendar_date(year, month, day).unwrap_or(date)
}

fn days_in_month(year: i32, month: Month) -> u8 {
    let leap = |y: i32| (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0);
    match month {
        Month::January | Month::March | Month::May | Month::July
        | Month::August | Month::October | Month::December => 31,
        Month::April | Month::June | Month::September | Month::November => 30,
        Month::February => if leap(year) { 29 } else { 28 },
    }
}

// ── HTML report renderer ─────────────────────────────────────────────────────

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn fmt_number(n: i64) -> String {
    let s = n.to_string();
    let (sign, digits) = if s.starts_with('-') { ("-", &s[1..]) } else { ("", s.as_str()) };
    let formatted = digits
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(|c| std::str::from_utf8(c).unwrap_or(""))
        .collect::<Vec<_>>()
        .join(",");
    format!("{sign}{formatted}")
}

pub fn render_html(bundle: &ReportBundle) -> String {
    let mut records_html = String::new();
    for rec in &bundle.records {
        let fields_html = rec
            .fields
            .iter()
            .map(|(k, v)| {
                format!(
                    "<tr><td class='fk'>{}</td><td>{}</td></tr>",
                    html_escape(k),
                    html_escape(v)
                )
            })
            .collect::<String>();

        let shots_html = if rec.screenshots.is_empty() {
            String::new()
        } else {
            let thumbs = rec
                .screenshots
                .iter()
                .map(|url| {
                    format!(
                        "<a class='shot' href='{u}' target='_blank' rel='noreferrer'>\
                         <img loading='lazy' src='{u}' alt='screenshot'></a>",
                        u = html_escape(url)
                    )
                })
                .collect::<String>();
            format!("<div class='shots'>{thumbs}</div>")
        };

        let bonus = rec.final_pay - rec.auto_pay;
        records_html.push_str(&format!(
            "<section class='card'>\
               <div class='card-head'>\
                 <div><h3>{cat}</h3><p class='sub'>{name}</p></div>\
                 <span class='pill'>{id}</span>\
               </div>\
               <div class='pay-row'>\
                 <span>Auto: <b>{auto}</b></span>\
                 <span>Final: <b class='editable' contenteditable='true' \
                       spellcheck='false'>{final}</b></span>\
                 <span class='bonus {bonus_cls}'>Bonus: {bonus}</span>\
               </div>\
               <table>{fields}</table>\
               {shots}\
             </section>",
            cat   = html_escape(&rec.category),
            name  = html_escape(&rec.staff_name),
            id    = html_escape(&rec.record_id),
            auto  = fmt_number(rec.auto_pay),
            final = fmt_number(rec.final_pay),
            bonus = fmt_number(bonus),
            bonus_cls = if bonus > 0 { "pos" } else { "" },
            fields = fields_html,
            shots  = shots_html,
        ));
    }

    let summary_rows = bundle
        .cat_totals
        .iter()
        .map(|(name, totals)| {
            format!(
                "<tr><td>{name}</td><td>{}</td><td>{}</td><td>{}</td><td class='bonus {cls}'>{}</td></tr>",
                totals.count,
                fmt_number(totals.auto_pay),
                fmt_number(totals.final_pay),
                fmt_number(totals.final_pay - totals.auto_pay),
                cls = if totals.final_pay > totals.auto_pay { "pos" } else { "" },
                name = html_escape(name),
            )
        })
        .collect::<String>();

    // ── CSS design system ─────────────────────────────────────────────────────
    // Palette: charcoal background (#0b0f14), blurple accent (#5865F2),
    //          mint positive (#23D18B), slate borders (#223047).
    // Typography: Inter stack, 13 px base, generous line-height.
    let css = r"
:root{color-scheme:dark;--bg:#0b0f14;--surface:#111826;--border:#223047;
--text:#e7edf5;--muted:#8fa3bf;--accent:#5865F2;--mint:#23D18B;
--amber:#FEE75C;--radius:20px;--shadow:0 8px 24px rgba(0,0,0,.3)}
*{box-sizing:border-box;margin:0;padding:0}
body{font-family:Inter,system-ui,sans-serif;font-size:13px;line-height:1.6;
background:var(--bg);color:var(--text);padding:24px}
a{color:inherit;text-decoration:none}
.wrapper{max-width:1200px;margin:0 auto;display:flex;flex-direction:column;gap:16px}
/* hero */
.hero{background:linear-gradient(160deg,#111826,#0f1623);border:1px solid var(--border);
border-radius:var(--radius);padding:28px;box-shadow:var(--shadow)}
.hero h1{font-size:22px;font-weight:800;letter-spacing:-.02em}
.hero p{color:var(--muted);margin-top:4px}
/* stat grid */
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:12px;margin-top:20px}
.stat{background:rgba(255,255,255,.03);border:1px solid rgba(255,255,255,.07);
border-radius:16px;padding:14px}
.stat .k{font-size:11px;text-transform:uppercase;letter-spacing:.08em;color:var(--muted)}
.stat .v{font-size:24px;font-weight:800;margin-top:6px;color:var(--accent)}
/* toolbar */
.toolbar{display:flex;gap:10px;flex-wrap:wrap;margin-top:18px}
button{background:var(--accent);color:#fff;border:0;border-radius:999px;
padding:9px 18px;font-weight:700;cursor:pointer;font-size:12px;transition:opacity .15s}
button:hover{opacity:.85}
/* cards */
.card{background:var(--surface);border:1px solid var(--border);border-radius:var(--radius);
padding:20px;box-shadow:var(--shadow)}
.card-head{display:flex;justify-content:space-between;align-items:flex-start;gap:16px}
.card-head h3{font-size:15px;font-weight:700}
.sub{color:var(--muted);font-size:12px;margin-top:3px}
.pill{background:#1b2940;border:1px solid #2a3d5b;color:#cfe0ff;
padding:5px 10px;border-radius:999px;font-size:11px;white-space:nowrap;flex-shrink:0}
/* pay row */
.pay-row{display:flex;gap:20px;margin:12px 0;font-size:13px;flex-wrap:wrap}
.pay-row b{font-weight:700}
.editable{display:inline-block;min-width:80px;padding:2px 8px;
border-bottom:1.5px dashed var(--accent);border-radius:6px;
background:rgba(88,101,242,.08);cursor:text}
.bonus.pos{color:var(--mint)}
/* table */
table{width:100%;border-collapse:collapse;margin-top:10px}
td,th{border-bottom:1px solid rgba(255,255,255,.07);padding:8px 10px;
text-align:left;vertical-align:top;font-size:12px}
.fk{color:var(--muted);width:34%;font-weight:600}
/* screenshots */
.shots{display:grid;grid-template-columns:repeat(auto-fill,minmax(160px,1fr));
gap:10px;margin-top:14px}
.shot img{width:100%;height:110px;object-fit:cover;border-radius:14px;
border:1px solid rgba(255,255,255,.1);display:block}
/* summary */
.summary{overflow-x:auto}
.summary table th{color:var(--muted);font-size:11px;text-transform:uppercase;
letter-spacing:.06em;padding-bottom:10px}
/* toast */
.toast{position:fixed;bottom:20px;right:20px;background:var(--surface);
border:1px solid var(--border);padding:10px 16px;border-radius:12px;
display:none;font-size:12px;box-shadow:var(--shadow)}
@media print{.toolbar{display:none}.hero{box-shadow:none}}
";

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Payment Report — {month}</title>
<style>{css}</style>
</head>
<body>
<div class="wrapper">
  <section class="hero">
    <h1>Payment Report — {month}</h1>
    <p>Auto-generated monthly summary · click <b>Final</b> amounts to edit before export.</p>
    <div class="grid">
      <div class="stat"><div class="k">Records</div><div class="v">{total_records}</div></div>
      <div class="stat"><div class="k">Screenshots</div><div class="v">{total_screenshots}</div></div>
      <div class="stat"><div class="k">Grand Auto</div><div class="v">{grand_auto}</div></div>
      <div class="stat"><div class="k">Grand Final</div><div class="v">{grand_final}</div></div>
    </div>
    <div class="toolbar">
      <button onclick="window.print()">🖨 Print / PDF</button>
      <button onclick="copySummary()">📋 Copy Summary</button>
    </div>
  </section>

  <section class="card summary">
    <h2 style="margin-bottom:14px;font-size:16px">Category Summary</h2>
    <table>
      <thead>
        <tr><th>Category</th><th>Count</th><th>Auto</th><th>Final</th><th>Bonus</th></tr>
      </thead>
      <tbody>{summary_rows}</tbody>
    </table>
  </section>

  {records_html}
</div>
<div id="toast" class="toast">Copied to clipboard ✓</div>
<script>
function copySummary() {{
  const text = [
    document.querySelector('.hero').innerText.trim(),
    document.querySelector('.summary').innerText.trim()
  ].join('\n\n');
  navigator.clipboard.writeText(text).then(() => {{
    const t = document.getElementById('toast');
    t.style.display = 'block';
    setTimeout(() => t.style.display = 'none', 1600);
  }});
}}
</script>
</body>
</html>"#,
        month = html_escape(&bundle.month_label),
        total_records = bundle.total_records,
        total_screenshots = bundle.total_screenshots,
        grand_auto = fmt_number(bundle.grand_auto),
        grand_final = fmt_number(bundle.grand_final),
        summary_rows = summary_rows,
        records_html = records_html,
        css = css,
    )
}
