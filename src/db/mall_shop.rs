use crate::BotError;
use sqlx::PgPool;
use time::{Date, Duration, Month};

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
        Month::January | Month::March | Month::May | Month::July | Month::August | Month::October | Month::December => 31,
        Month::April | Month::June | Month::September | Month::November => 30,
        Month::February => if leap(year) { 29 } else { 28 },
    }
}

pub fn next_due_date(frequency: &str, periods: i32, start: Date) -> Option<Date> {
    let periods = periods.max(1);
    Some(match frequency {
        "daily" => start + Duration::days(periods as i64),
        "weekly" => start + Duration::weeks(periods as i64),
        "monthly" => add_months(start, periods),
        "yearly" => add_months(start, periods * 12),
        _ => return None,
    })
}

pub async fn activate_mall_shop(pool: &PgPool, form_id: i64) -> Result<(), BotError> {
    let row = sqlx::query_as::<_, (String, i32)>(
        "SELECT payment_frequency, paid_periods FROM mall_shop WHERE id = $1",
    )
    .bind(form_id)
    .fetch_one(pool)
    .await?;
    let today = time::OffsetDateTime::now_utc().date();
    let due = next_due_date(&row.0, row.1, today).unwrap_or(today);
    sqlx::query(
        r#"
        UPDATE mall_shop
        SET paid_until = $2,
            next_due_date = $2
        WHERE id = $1
        "#,
    )
    .bind(form_id)
    .bind(due)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_due_alerts(pool: &PgPool) -> Result<Vec<(i64, String, i64, Option<Date>, String)>, BotError> {
    let rows = sqlx::query_as::<_, (i64, String, i64, Option<Date>, String)>(
        r#"
        SELECT id, ingame_name, amount_of_shops, next_due_date, total_amount::text
        FROM mall_shop
        WHERE status = 'approved'
          AND next_due_date IS NOT NULL
          AND (
                (next_due_date <= CURRENT_DATE AND next_due_date > CURRENT_DATE - INTERVAL '3 days' AND last_due_alert_for IS DISTINCT FROM next_due_date)
             OR (next_due_date < CURRENT_DATE - INTERVAL '3 days' AND last_overdue_alert_for IS DISTINCT FROM next_due_date)
          )
        ORDER BY next_due_date ASC, id ASC
        "#,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn mark_alert_sent(pool: &PgPool, form_id: i64, overdue: bool, due_date: Date) -> Result<(), BotError> {
    if overdue {
        sqlx::query("UPDATE mall_shop SET last_overdue_alert_for = $2 WHERE id = $1")
            .bind(form_id)
            .bind(due_date)
            .execute(pool)
            .await?;
    } else {
        sqlx::query("UPDATE mall_shop SET last_due_alert_for = $2 WHERE id = $1")
            .bind(form_id)
            .bind(due_date)
            .execute(pool)
            .await?;
    }
    Ok(())
}
