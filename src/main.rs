use recrep::{
    cache::AppCache,
    commands,
    config::Config,
    db::pool::create_pool,
    discord_intents,
    tasks,
    Data,
};
use aws_config::BehaviorVersion;
use aws_sdk_s3::config::{Credentials, Region};
use poise::serenity_prelude as serenity;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};
use tokio::signal;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    dotenvy::dotenv().ok();
    let config = Config::from_env()?;
    init_logging(&config);

    let pool = create_pool(&config).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    let shared_config = config.clone();
    let aws_base_config = aws_config::load_defaults(BehaviorVersion::latest()).await;
    let s3_conf = aws_sdk_s3::config::Builder::from(&aws_base_config)
        .endpoint_url(shared_config.s3_endpoint.clone())
        .region(Region::new(shared_config.s3_region.clone()))
        .credentials_provider(Credentials::new(
            shared_config.s3_access_key_id.clone(),
            shared_config.s3_secret_access_key.clone(),
            None,
            None,
            "static",
        ))
        .force_path_style(true)
        .build();
    let s3_client = aws_sdk_s3::Client::from_conf(s3_conf);

    let http_client = reqwest::Client::builder()
        .user_agent("recrep-bot/1.0")
        .build()?;
    let cache = AppCache::new();

    let data = Data {
        pool: pool.clone(),
        cache: cache.clone(),
        config: shared_config.clone(),
        http_client,
        s3_client,
    };

    let options = poise::FrameworkOptions {
        on_error: |error| {
            Box::pin(async move {
                if let Err(e) = poise::builtins::on_error(error).await {
                    tracing::error!(error = %e, "error while handling command error");
                }
            })
        },
        pre_command: |ctx| {
            Box::pin(async move {
                tracing::info!(
                    command = ctx.command().name,
                    user_id = ctx.author().id.get(),
                    guild_id = ?ctx.guild_id().map(|id| id.get()),
                    "command start"
                );
            })
        },
        commands: vec![
            commands::recruitment::recruitment(),
            commands::progress::progress(),
            commands::invoice::invoice(),
            commands::mall_shop::mall_shop(),
            commands::supplier::supplier(),
            commands::demolition::report_demolition(),
            commands::demolition::request_demolition(),
            commands::eviction::eviction(),
            commands::scroll::scroll(),
            commands::approval::list_pending(),
            commands::approval::list_held(),
            commands::approval::resend_pending(),
            commands::approval::approve_all(),
            commands::approval::bulk_deny(),
            commands::form_history::form_history(),
            commands::analytics::analytics(),
            commands::audit_log::audit_log(),
            commands::help::help(),
            commands::export_csv::export_csv(),
            commands::form_edit::form_edit(),
            commands::lookup::lookup_recruitment(),
            commands::lookup::lookup_invoice(),
            commands::lookup::lookup_mall_shop(),
            commands::lookup::lookup_player(),
            commands::leaderboard::leaderboard(),
            commands::stats::stats(),
            commands::admin::set_approval_channel(),
            commands::admin::set_log_channel(),
            commands::admin::set_community_guild(),
            commands::admin::set_player_role(),
            commands::admin::set_mall_shop_alert_channel(),
            commands::admin::role(),
            commands::admin::view_config(),
            commands::admin::status(),
            commands::admin::recalculate_reputation(),
            commands::admin::refresh_stats(),
            commands::admin::set_bonus(),
            commands::admin::shutdown(),
            commands::payment_report::payment_report(),
        ],
        event_handler: |ctx, event, _framework, data| {
            Box::pin(async move {
                if let serenity::FullEvent::InteractionCreate { interaction } = event {
                    match interaction {
                        serenity::Interaction::Component(component) => {
                            if let Err(e) = recrep::interactions::approval_buttons::handle_component(ctx, data, component).await {
                                tracing::error!(error = %e, "component interaction handler failed");
                            }
                        }
                        serenity::Interaction::Modal(modal) => {
                            if let Err(e) = recrep::interactions::approval_buttons::handle_modal(ctx, data, modal).await {
                                tracing::error!(error = %e, "modal interaction handler failed");
                            }
                        }
                        _ => {}
                    }
                }
                Ok(())
            })
        },
        ..Default::default()
    };

    let framework = poise::Framework::builder()
        .options(options)
        .setup(move |ctx, ready, framework| {
            let data = data.clone();
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                tracing::info!(
                    user = %ready.user.name,
                    id = %ready.user.id.get(),
                    guild_count = ready.guilds.len(),
                    "bot connected"
                );
                tasks::db_keepalive::spawn(ctx.clone(), data.clone());
                tasks::stat_cache_refresh::spawn(data.clone());
                tasks::mall_alerts::spawn(ctx.clone(), data.clone());
                Ok(data)
            })
        })
        .build();

    let mut client = serenity::Client::builder(shared_config.discord_token.clone(), discord_intents())
        .framework(framework)
        .await?;

    let run = client.start_autosharded();
    tokio::pin!(run);
    tokio::select! {
        result = &mut run => {
            result?;
        }
        _ = signal::ctrl_c() => {
            tracing::info!("shutdown signal received");
        }
    }
    pool.close().await;
    tracing::info!("shutdown complete");
    Ok(())
}

fn init_logging(config: &Config) {
    let filter = EnvFilter::try_from_env("LOG_LEVEL").unwrap_or_else(|_| EnvFilter::new(&config.log_level));
    let file_appender = tracing_appender::rolling::daily("logs", "recrep.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    let _guard = Box::leak(Box::new(guard));
    let layer = if config.log_format == "json" {
        fmt::layer().json().with_writer(non_blocking).boxed()
    } else {
        fmt::layer().pretty().with_writer(non_blocking).boxed()
    };
    tracing_subscriber::registry().with(filter).with(layer).init();
}
