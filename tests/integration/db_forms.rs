use recrep::{db::forms, models::FormTable};
use serde_json::json;

#[sqlx::test(migrations = "./migrations")]
async fn insert_and_transition_forms(pool: sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    sqlx::query("INSERT INTO staff_member (discord_id, display_name) VALUES ($1, $2)")
        .bind(1001_i64)
        .bind("Tester")
        .execute(&pool)
        .await?;

    let id = forms::insert_form(
        &pool,
        FormTable::Recruitment,
        &std::collections::HashMap::from([
            ("submitted_by".to_string(), json!(1001_i64)),
            ("submitter_display".to_string(), json!("Tester")),
            ("screenshot_urls".to_string(), json!("")),
            ("ingame_username".to_string(), json!("Steve_123")),
            ("nickname".to_string(), json!("Steve")),
            ("plots".to_string(), json!(2)),
            ("discord_username".to_string(), json!("")),
            ("age".to_string(), json!("")),
            ("referred_by".to_string(), json!("")),
        ]),
    )
    .await?;

    assert_eq!(forms::get_form_status(&pool, FormTable::Recruitment, id).await?, Some(recrep::models::FormStatus::Pending));
    assert!(forms::approve_form(&pool, FormTable::Recruitment, id, 2002).await?);
    assert_eq!(forms::get_form_status(&pool, FormTable::Recruitment, id).await?, Some(recrep::models::FormStatus::Approved));
    assert!(!forms::approve_form(&pool, FormTable::Recruitment, id, 2002).await?);

    let form = forms::get_full_form(&pool, FormTable::Recruitment, id).await?.expect("form exists");
    assert_eq!(form["ingame_username"], json!("Steve_123"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn field_updates_and_pending_queue(pool: sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    sqlx::query("INSERT INTO staff_member (discord_id, display_name) VALUES ($1, $2)")
        .bind(1001_i64)
        .bind("Tester")
        .execute(&pool)
        .await?;

    let id = forms::insert_form(
        &pool,
        FormTable::ProgressReport,
        &std::collections::HashMap::from([
            ("submitted_by".to_string(), json!(1001_i64)),
            ("submitter_display".to_string(), json!("Tester")),
            ("screenshot_urls".to_string(), json!("")),
            ("project_name".to_string(), json!("Bridge")),
            ("project_type".to_string(), json!("general")),
            ("time_spent".to_string(), json!("2h")),
            ("hours_parsed".to_string(), json!(2.0)),
            ("note".to_string(), json!("")),
            ("helper_mentions".to_string(), json!("")),
            ("helper_ids".to_string(), json!([])),
        ]),
    )
    .await?;

    forms::update_form_field(&pool, FormTable::ProgressReport, id, "note", json!("Updated note"), 1001).await?;
    let pending = forms::get_all_pending(&pool).await?;
    assert!(pending.iter().any(|f| f.id == id && f.table == FormTable::ProgressReport));
    assert!(forms::hold_form(&pool, FormTable::ProgressReport, id, 2002, Some("needs review")).await?);
    assert_eq!(forms::get_form_status(&pool, FormTable::ProgressReport, id).await?, Some(recrep::models::FormStatus::Hold));
    Ok(())
}


#[sqlx::test(migrations = "./migrations")]
async fn update_form_field_rejects_disallowed_field(pool: sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    sqlx::query("INSERT INTO staff_member (discord_id, display_name) VALUES ($1, $2)")
        .bind(1001_i64)
        .bind("Tester")
        .execute(&pool)
        .await?;

    let id = forms::insert_form(
        &pool,
        FormTable::Recruitment,
        &std::collections::HashMap::from([
            ("submitted_by".to_string(), json!(1001_i64)),
            ("submitter_display".to_string(), json!("Tester")),
            ("screenshot_urls".to_string(), json!("")),
            ("ingame_username".to_string(), json!("Steve_123")),
            ("nickname".to_string(), json!("Steve")),
            ("plots".to_string(), json!(2)),
            ("discord_username".to_string(), json!("")),
            ("age".to_string(), json!("")),
            ("referred_by".to_string(), json!("")),
        ]),
    )
    .await?;

    let err = forms::update_form_field(&pool, FormTable::Recruitment, id, "submitted_by", json!(123_i64), 1001).await.unwrap_err();
    assert!(matches!(err, recrep::BotError::InvalidField(_)));
    Ok(())
}
