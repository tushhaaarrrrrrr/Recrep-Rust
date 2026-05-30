use recrep::db::roles;

#[sqlx::test(migrations = "./migrations")]
async fn role_grant_revoke_and_sync(pool: sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    sqlx::query("INSERT INTO staff_member (discord_id, display_name) VALUES ($1, $2)")
        .bind(7_i64)
        .bind("Moderator")
        .execute(&pool)
        .await?;
    roles::grant_role(&pool, 7, "sr_mod", Some(1)).await?;
    roles::sync_co_mayor(&pool, 7).await?;
    let all = roles::get_all_roles(&pool, 7).await?;
    assert!(all.iter().any(|r| r.role_name() == "sr_mod"));
    assert!(all.iter().any(|r| r.role_name() == "co_mayor"));
    assert_eq!(roles::permission_level(&pool, 7).await?, 3);

    roles::revoke_role(&pool, 7, "sr_mod").await?;
    roles::sync_co_mayor(&pool, 7).await?;
    let all = roles::get_all_roles(&pool, 7).await?;
    assert!(!all.iter().any(|r| r.role_name() == "sr_mod"));
    assert!(!all.iter().any(|r| r.role_name() == "co_mayor"));
    Ok(())
}


#[sqlx::test(migrations = "./migrations")]
async fn permission_level_matrix(pool: sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    sqlx::query("INSERT INTO staff_member (discord_id, display_name) VALUES ($1, $2)")
        .bind(8_i64)
        .bind("Admin")
        .execute(&pool)
        .await?;
    roles::grant_role(&pool, 8, "jr_mod", Some(1)).await?;
    assert_eq!(roles::permission_level(&pool, 8).await?, 2);
    roles::grant_role(&pool, 8, "sr_admin", Some(1)).await?;
    assert_eq!(roles::permission_level(&pool, 8).await?, 5);
    roles::grant_role(&pool, 8, "chf_admin", Some(1)).await?;
    assert_eq!(roles::permission_level(&pool, 8).await?, 6);
    Ok(())
}
