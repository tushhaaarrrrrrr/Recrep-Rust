use sqlx::PgPool;

pub async fn setup_test_db() -> PgPool {
    let url = std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL must be set");
    let pool = PgPool::connect(&url).await.expect("connect test db");
    sqlx::migrate!("./migrations").run(&pool).await.expect("run migrations");
    pool
}

pub async fn teardown_test_db(pool: &PgPool, _suffix: &str) {
    let _ = sqlx::query("TRUNCATE TABLE audit_log, bonus_config, reputation_log, scroll_completion, eviction_report, demolition_request, demolition_report, supplier, mall_shop, purchase_invoice, progress_report, recruitment, user_roles, guild_config, staff_member RESTART IDENTITY CASCADE")
        .execute(pool)
        .await;
}
