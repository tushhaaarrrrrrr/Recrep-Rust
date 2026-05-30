use recrep::db::reputation;

#[sqlx::test(migrations = "./migrations")]
async fn reputation_roundtrip_and_refresh(pool: sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    reputation::add_reputation(&pool, 42, 10, "test", "approval", Some(1)).await?;
    reputation::add_reputation(&pool, 42, 5, "test", "approval", Some(2)).await?;

    let board = reputation::get_leaderboard(&pool, "reputation", "all").await?;
    assert_eq!(board.first().map(|r| r.points), Some(15));

    let stats = reputation::get_user_stats(&pool, 42, "all").await?;
    assert_eq!(stats.counts.get("reputation"), Some(&15));
    assert_eq!(stats.counts.get("approval"), Some(&2));

    reputation::refresh_all_reputation(&pool).await?;
    let board_after = reputation::get_leaderboard(&pool, "reputation", "all").await?;
    assert_eq!(board_after.first().map(|r| r.points), Some(15));
    Ok(())
}


#[sqlx::test(migrations = "./migrations")]
async fn reputation_total_updates_staff_member(pool: sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    reputation::add_reputation(&pool, 99, 12, "test", "approval", Some(1)).await?;
    let rep: i64 = sqlx::query_scalar("SELECT reputation FROM staff_member WHERE discord_id = $1")
        .bind(99_i64)
        .fetch_one(&pool)
        .await?;
    assert_eq!(rep, 12);
    Ok(())
}
