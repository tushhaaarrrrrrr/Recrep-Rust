use crate::{models::StaffRole, BotError};
use sqlx::PgPool;

fn normalize(role: &str) -> Option<(String, String, Option<i32>)> {
    let role = StaffRole::from_str(role)?;
    let (layer, rank) = if role.is_authority() {
        ("authority".to_string(), role.rank().map(|r| r as i32))
    } else {
        ("functional".to_string(), None)
    };
    Some((role.role_name().to_string(), layer, rank))
}

pub async fn grant_role(
    pool: &PgPool,
    user_id: u64,
    role: &str,
    granted_by: Option<u64>,
) -> Result<(), BotError> {
    let (role, layer, rank) = normalize(role).ok_or_else(|| BotError::InvalidField(role.to_string()))?;
    sqlx::query(
        r#"
        INSERT INTO user_roles (user_id, role, role_layer, rank, granted_by)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (user_id, role) DO UPDATE SET
            role_layer = EXCLUDED.role_layer,
            rank = EXCLUDED.rank,
            granted_by = EXCLUDED.granted_by,
            granted_at = NOW()
        "#,
    )
    .bind(user_id as i64)
    .bind(role)
    .bind(layer)
    .bind(rank)
    .bind(granted_by.map(|v| v as i64))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn revoke_role(pool: &PgPool, user_id: u64, role: &str) -> Result<(), BotError> {
    let role = StaffRole::from_str(role).ok_or_else(|| BotError::InvalidField(role.to_string()))?;
    sqlx::query("DELETE FROM user_roles WHERE user_id = $1 AND role = $2")
        .bind(user_id as i64)
        .bind(role.role_name())
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_user_roles(pool: &PgPool, user_id: u64) -> Result<Vec<StaffRole>, BotError> {
    let rows = sqlx::query_scalar::<_, String>(
        "SELECT role FROM user_roles WHERE user_id = $1 ORDER BY role",
    )
    .bind(user_id as i64)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().filter_map(|r| StaffRole::from_str(&r)).collect())
}

pub async fn permission_level(pool: &PgPool, user_id: u64) -> Result<u8, BotError> {
    let roles = get_user_roles(pool, user_id).await?;
    let mut level = 0u8;
    for role in roles {
        level = level.max(role.permission_level());
    }
    Ok(level)
}

pub async fn sync_co_mayor(pool: &PgPool, user_id: u64) -> Result<(), BotError> {
    let roles = get_user_roles(pool, user_id).await?;
    let highest = roles.iter().filter_map(|r| r.rank()).max().unwrap_or(0);
    if highest >= 2 {
        grant_role(pool, user_id, "co_mayor", None).await?;
    } else {
        sqlx::query("DELETE FROM user_roles WHERE user_id = $1 AND role = 'co_mayor'")
            .bind(user_id as i64)
            .execute(pool)
            .await?;
    }
    Ok(())
}

pub async fn get_all_roles(pool: &PgPool, user_id: u64) -> Result<Vec<StaffRole>, BotError> {
    get_user_roles(pool, user_id).await
}
