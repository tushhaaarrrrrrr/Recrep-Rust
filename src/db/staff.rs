use crate::BotError;
use sqlx::PgPool;

pub async fn upsert_staff_member(pool: &PgPool, discord_id: u64, display_name: Option<&str>) -> Result<(), BotError> {
    sqlx::query(
        r#"
        INSERT INTO staff_member (discord_id, display_name)
        VALUES ($1, $2)
        ON CONFLICT (discord_id) DO UPDATE SET
            display_name = COALESCE(EXCLUDED.display_name, staff_member.display_name),
            updated_at = NOW()
        "#,
    )
    .bind(discord_id as i64)
    .bind(display_name)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn add_reputation_points(pool: &PgPool, staff_id: u64, points: i32) -> Result<(), BotError> {
    sqlx::query(
        r#"
        UPDATE staff_member
        SET reputation = reputation + $2,
            updated_at = NOW()
        WHERE discord_id = $1
        "#,
    )
    .bind(staff_id as i64)
    .bind(points)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn set_reputation(pool: &PgPool, staff_id: u64, points: i64) -> Result<(), BotError> {
    sqlx::query(
        r#"
        UPDATE staff_member
        SET reputation = $2, updated_at = NOW()
        WHERE discord_id = $1
        "#,
    )
    .bind(staff_id as i64)
    .bind(points)
    .execute(pool)
    .await?;
    Ok(())
}
