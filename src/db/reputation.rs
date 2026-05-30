use crate::{
    models::{LeaderboardRow, UserStatCounts},
    BotError,
};
use sqlx::PgPool;
use std::collections::HashMap;

pub async fn add_reputation(
    pool: &PgPool,
    staff_id: u64,
    points: i32,
    reason: &str,
    form_type: &str,
    form_id: Option<i64>,
) -> Result<(), BotError> {
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO staff_member (discord_id) VALUES ($1) ON CONFLICT (discord_id) DO NOTHING")
        .bind(staff_id as i64)
        .execute(tx.as_mut())
        .await?;
    sqlx::query(
        r#"
        INSERT INTO reputation_log (staff_id, points, reason, form_type, form_id)
        VALUES ($1,$2,$3,$4,$5)
        "#,
    )
    .bind(staff_id as i64)
    .bind(points)
    .bind(reason)
    .bind(form_type)
    .bind(form_id)
    .execute(tx.as_mut())
    .await?;
    sqlx::query(
        r#"
        UPDATE staff_member
        SET reputation = reputation + $2, updated_at = NOW()
        WHERE discord_id = $1
        "#,
    )
    .bind(staff_id as i64)
    .bind(points)
    .execute(tx.as_mut())
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn refresh_all_reputation(pool: &PgPool) -> Result<(), BotError> {
    let mut tx = pool.begin().await?;
    sqlx::query("UPDATE staff_member SET reputation = 0").execute(tx.as_mut()).await?;
    let rows = sqlx::query_as::<_, (i64, i64)>(
        "SELECT staff_id, COALESCE(SUM(points),0) AS points FROM reputation_log GROUP BY staff_id",
    )
    .fetch_all(tx.as_mut())
    .await?;
    for (staff_id, points) in rows {
        sqlx::query("UPDATE staff_member SET reputation = $2, updated_at = NOW() WHERE discord_id = $1")
            .bind(staff_id)
            .bind(points)
            .execute(tx.as_mut())
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn leaderboard_from_view(pool: &PgPool, view: &str) -> Result<Vec<LeaderboardRow>, BotError> {
    let sql = format!(
        r#"
        SELECT r.staff_id, COALESCE(sm.display_name, r.staff_id::text) AS name, r.points
        FROM {} r
        LEFT JOIN staff_member sm ON sm.discord_id = r.staff_id
        ORDER BY r.points DESC, name ASC
        "#,
        view
    );
    let rows = sqlx::query_as::<_, LeaderboardRow>(&sql).fetch_all(pool).await?;
    Ok(rows)
}

pub async fn get_leaderboard(
    pool: &PgPool,
    category: &str,
    period: &str,
) -> Result<Vec<LeaderboardRow>, BotError> {
    if category == "reputation" {
        let view = match period {
            "weekly" => "weekly_reputation",
            "biweekly" => "biweekly_reputation",
            "monthly" => "monthly_reputation",
            "all" => {
                return leaderboard_all_time(pool).await;
            }
            _ => return Err(BotError::ParseError(period.to_string())),
        };
        return leaderboard_from_view(pool, view).await;
    }

    let sql = match period {
        "weekly" => r#"
            SELECT rl.staff_id, COALESCE(sm.display_name, rl.staff_id::text) AS name, COUNT(*)::BIGINT AS points
            FROM reputation_log rl
            LEFT JOIN staff_member sm ON sm.discord_id = rl.staff_id
            WHERE rl.form_type = $1 AND rl.created_at >= date_trunc('week', CURRENT_TIMESTAMP AT TIME ZONE 'UTC')
            GROUP BY rl.staff_id, sm.display_name
            ORDER BY points DESC, name ASC
        "#,
        "biweekly" => r#"
            SELECT rl.staff_id, COALESCE(sm.display_name, rl.staff_id::text) AS name, COUNT(*)::BIGINT AS points
            FROM reputation_log rl
            LEFT JOIN staff_member sm ON sm.discord_id = rl.staff_id
            WHERE rl.form_type = $1 AND rl.created_at >= date_trunc('week', CURRENT_TIMESTAMP AT TIME ZONE 'UTC') - INTERVAL '1 week'
            GROUP BY rl.staff_id, sm.display_name
            ORDER BY points DESC, name ASC
        "#,
        "monthly" => r#"
            SELECT rl.staff_id, COALESCE(sm.display_name, rl.staff_id::text) AS name, COUNT(*)::BIGINT AS points
            FROM reputation_log rl
            LEFT JOIN staff_member sm ON sm.discord_id = rl.staff_id
            WHERE rl.form_type = $1 AND rl.created_at >= date_trunc('month', CURRENT_TIMESTAMP AT TIME ZONE 'UTC')
            GROUP BY rl.staff_id, sm.display_name
            ORDER BY points DESC, name ASC
        "#,
        "all" => r#"
            SELECT rl.staff_id, COALESCE(sm.display_name, rl.staff_id::text) AS name, COUNT(*)::BIGINT AS points
            FROM reputation_log rl
            LEFT JOIN staff_member sm ON sm.discord_id = rl.staff_id
            WHERE rl.form_type = $1
            GROUP BY rl.staff_id, sm.display_name
            ORDER BY points DESC, name ASC
        "#,
        _ => return Err(BotError::ParseError(period.to_string())),
    };
    let rows = sqlx::query_as::<_, LeaderboardRow>(sql)
        .bind(category)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

async fn leaderboard_all_time(pool: &PgPool) -> Result<Vec<LeaderboardRow>, BotError> {
    let rows = sqlx::query_as::<_, LeaderboardRow>(
        r#"
        SELECT sm.discord_id AS staff_id,
               COALESCE(sm.display_name, sm.discord_id::text) AS name,
               sm.reputation AS points
        FROM staff_member sm
        ORDER BY points DESC, name ASC
        "#,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_user_stats(pool: &PgPool, user_id: u64, period: &str) -> Result<UserStatCounts, BotError> {
    let period_filter = match period {
        "weekly"   => "AND submitted_at >= date_trunc('week', CURRENT_TIMESTAMP AT TIME ZONE 'UTC')",
        "biweekly" => "AND submitted_at >= date_trunc('week', CURRENT_TIMESTAMP AT TIME ZONE 'UTC') - INTERVAL '1 week'",
        "monthly"  => "AND submitted_at >= date_trunc('month', CURRENT_TIMESTAMP AT TIME ZONE 'UTC')",
        "all"      => "",
        _ => return Err(BotError::ParseError(period.to_string())),
    };

    // Single UNION ALL query instead of 9 separate round-trips.
    let sql = format!(
        "SELECT 'recruitment'       AS t, COUNT(*)::BIGINT FROM recruitment        WHERE submitted_by=$1 AND status='approved' {pf}
         UNION ALL
         SELECT 'progress_report',         COUNT(*)::BIGINT FROM progress_report   WHERE submitted_by=$1 AND status='approved' {pf}
         UNION ALL
         SELECT 'purchase_invoice',         COUNT(*)::BIGINT FROM purchase_invoice  WHERE submitted_by=$1 AND status='approved' {pf}
         UNION ALL
         SELECT 'mall_shop',                COUNT(*)::BIGINT FROM mall_shop         WHERE submitted_by=$1 AND status='approved' {pf}
         UNION ALL
         SELECT 'supplier',                 COUNT(*)::BIGINT FROM supplier          WHERE submitted_by=$1 AND status='approved' {pf}
         UNION ALL
         SELECT 'demolition_report',        COUNT(*)::BIGINT FROM demolition_report WHERE submitted_by=$1 AND status='approved' {pf}
         UNION ALL
         SELECT 'demolition_request',       COUNT(*)::BIGINT FROM demolition_request WHERE submitted_by=$1 AND status='approved' {pf}
         UNION ALL
         SELECT 'eviction_report',          COUNT(*)::BIGINT FROM eviction_report   WHERE submitted_by=$1 AND status='approved' {pf}
         UNION ALL
         SELECT 'scroll_completion',        COUNT(*)::BIGINT FROM scroll_completion  WHERE submitted_by=$1 AND status='approved' {pf}",
        pf = period_filter,
    );

    let rows: Vec<(String, i64)> = sqlx::query_as(&sql)
        .bind(user_id as i64)
        .fetch_all(pool)
        .await?;

    let mut counts: HashMap<String, i64> = rows.into_iter().collect();

    let rep: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(points),0) FROM reputation_log WHERE staff_id = $1",
    )
    .bind(user_id as i64)
    .fetch_one(pool)
    .await?;
    counts.insert("reputation".into(), rep);

    Ok(UserStatCounts { counts })
}


async fn insert_reputation_entry(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    staff_id: i64,
    points: i32,
    reason: &str,
    form_type: &str,
    form_id: Option<i64>,
    created_at: time::OffsetDateTime,
) -> Result<(), BotError> {
    sqlx::query(
        "INSERT INTO staff_member (discord_id) VALUES ($1) ON CONFLICT (discord_id) DO NOTHING",
    )
    .bind(staff_id)
    .execute(tx.as_mut())
    .await?;
    sqlx::query(
        r#"
        INSERT INTO reputation_log (staff_id, points, reason, form_type, form_id, created_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(staff_id)
    .bind(points)
    .bind(reason)
    .bind(form_type)
    .bind(form_id)
    .bind(created_at)
    .execute(tx.as_mut())
    .await?;
    sqlx::query(
        "UPDATE staff_member SET reputation = reputation + $2, updated_at = NOW() WHERE discord_id = $1",
    )
    .bind(staff_id)
    .bind(points)
    .execute(tx.as_mut())
    .await?;
    Ok(())
}

pub async fn rebuild_reputation_history(pool: &PgPool) -> Result<(), BotError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM reputation_log").execute(tx.as_mut()).await?;
    sqlx::query("UPDATE staff_member SET reputation = 0, updated_at = NOW()").execute(tx.as_mut()).await?;

    // Recruitment
    {
        let rows = sqlx::query_as::<_, (i64, Option<i64>, Option<time::OffsetDateTime>, time::OffsetDateTime)>(
            "SELECT submitted_by, approved_by, approved_at, submitted_at FROM recruitment WHERE status = 'approved' ORDER BY COALESCE(approved_at, submitted_at), id",
        )
        .fetch_all(tx.as_mut())
        .await?;
        for (submitted_by, approved_by, approved_at, submitted_at) in rows {
            let at = approved_at.unwrap_or(submitted_at);
            let submitter_points = *crate::models::points::REP_POINTS.get("recruitment").unwrap_or(&0);
            if submitter_points > 0 {
                insert_reputation_entry(&mut tx, submitted_by, submitter_points, "Submitted recruitment", "recruitment", None, at).await?;
            }
            if let Some(approved_by) = approved_by {
                let approver_points = *crate::models::points::REP_POINTS.get("approval").unwrap_or(&0);
                if approver_points > 0 {
                    insert_reputation_entry(&mut tx, approved_by, approver_points, "Approved recruitment", "approval", None, at).await?;
                }
            }
        }
    }

    // Progress report
    {
        let rows = sqlx::query_as::<_, (i64, Option<i64>, Option<Vec<i64>>, Option<time::OffsetDateTime>, time::OffsetDateTime)>(
            "SELECT submitted_by, approved_by, helper_ids, approved_at, submitted_at FROM progress_report WHERE status = 'approved' ORDER BY COALESCE(approved_at, submitted_at), id",
        )
        .fetch_all(tx.as_mut())
        .await?;
        for (submitted_by, approved_by, helper_ids, approved_at, submitted_at) in rows {
            let at = approved_at.unwrap_or(submitted_at);
            let submitter_points = *crate::models::points::REP_POINTS.get("progress_report").unwrap_or(&0);
            if submitter_points > 0 {
                insert_reputation_entry(&mut tx, submitted_by, submitter_points, "Submitted progress report", "progress_report", None, at).await?;
            }
            if let Some(helper_ids) = helper_ids {
                let helper_points = *crate::models::points::REP_POINTS.get("progress_help").unwrap_or(&0);
                for helper_id in helper_ids {
                    if helper_points > 0 {
                        insert_reputation_entry(&mut tx, helper_id, helper_points, "Helped in progress report", "progress_help", None, at).await?;
                    }
                }
            }
            if let Some(approved_by) = approved_by {
                let approver_points = *crate::models::points::REP_POINTS.get("approval").unwrap_or(&0);
                if approver_points > 0 {
                    insert_reputation_entry(&mut tx, approved_by, approver_points, "Approved progress report", "approval", None, at).await?;
                }
            }
        }
    }

    macro_rules! replay_simple_table {
        ($table:literal, $form_type:literal) => {{
            let rows = sqlx::query_as::<_, (i64, Option<i64>, Option<time::OffsetDateTime>, time::OffsetDateTime)>(
                concat!("SELECT submitted_by, approved_by, approved_at, submitted_at FROM ", $table, " WHERE status = 'approved' ORDER BY COALESCE(approved_at, submitted_at), id"),
            )
            .fetch_all(tx.as_mut())
            .await?;
            for (submitted_by, approved_by, approved_at, submitted_at) in rows {
                let at = approved_at.unwrap_or(submitted_at);
                let submitter_points = *crate::models::points::REP_POINTS.get($form_type).unwrap_or(&0);
                if submitter_points > 0 {
                    insert_reputation_entry(&mut tx, submitted_by, submitter_points, concat!("Submitted ", $form_type), $form_type, None, at).await?;
                }
                if let Some(approved_by) = approved_by {
                    let approver_points = *crate::models::points::REP_POINTS.get("approval").unwrap_or(&0);
                    if approver_points > 0 {
                        insert_reputation_entry(&mut tx, approved_by, approver_points, concat!("Approved ", $form_type), "approval", None, at).await?;
                    }
                }
            }
        }};
    }

    replay_simple_table!("purchase_invoice", "purchase_invoice");
    replay_simple_table!("mall_shop", "mall_shop");
    replay_simple_table!("supplier", "supplier");
    replay_simple_table!("demolition_report", "demolition_report");
    replay_simple_table!("demolition_request", "demolition_request");
    replay_simple_table!("eviction_report", "eviction_report");

    {
        let rows = sqlx::query_as::<_, (i64, Option<i64>, String, Option<time::OffsetDateTime>, time::OffsetDateTime)>(
            "SELECT submitted_by, approved_by, scroll_type, approved_at, submitted_at FROM scroll_completion WHERE status = 'approved' ORDER BY COALESCE(approved_at, submitted_at), id",
        )
        .fetch_all(tx.as_mut())
        .await?;
        for (submitted_by, approved_by, scroll_type, approved_at, submitted_at) in rows {
            let at = approved_at.unwrap_or(submitted_at);
            let submitter_points = *crate::models::points::SCROLL_POINTS.get(scroll_type.as_str()).unwrap_or(&0);
            if submitter_points > 0 {
                insert_reputation_entry(&mut tx, submitted_by, submitter_points, "Submitted scroll completion", "scroll_completion", None, at).await?;
            }
            if let Some(approved_by) = approved_by {
                let approver_points = *crate::models::points::REP_POINTS.get("approval").unwrap_or(&0);
                if approver_points > 0 {
                    insert_reputation_entry(&mut tx, approved_by, approver_points, "Approved scroll completion", "approval", None, at).await?;
                }
            }
        }
    }

    tx.commit().await?;
    Ok(())
}
