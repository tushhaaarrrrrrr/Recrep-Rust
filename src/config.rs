use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub discord_token: String,
    pub discord_client_id: u64,
    pub owner_id: u64,
    pub database_url: String,
    pub s3_endpoint: String,
    pub s3_access_key_id: String,
    pub s3_secret_access_key: String,
    #[serde(default = "default_s3_region")]
    pub s3_region: String,
    pub s3_bucket_name: String,
    /// **Required for production.**
    ///
    /// The publicly reachable base URL Discord will use to load screenshots,
    /// report links, and CSV exports that appear in approval and log embeds.
    ///
    /// Discord fetches embed images and hyperlinks from the open internet, so
    /// this must be a host that is reachable without a VPN or LAN — a
    /// localhost or private-IP address will result in broken images in every
    /// embed.
    ///
    /// Good values:
    ///   Cloudflare R2 public bucket : `https://<account>.r2.dev`
    ///   Custom domain (R2 / CDN)    : `https://cdn.example.com`
    ///   MinIO behind nginx / Caddy  : `https://minio.example.com`
    ///
    /// For local dev, expose MinIO with `ngrok http 9000` and put the ngrok
    /// URL here so Discord can actually render the screenshots you upload.
    pub s3_public_base_url: String,
    #[serde(default = "default_log_level")]
    pub log_level: String,
    #[serde(default = "default_log_format")]
    pub log_format: String,
    #[serde(default = "default_db_max_connections")]
    pub db_max_connections: u32,
    #[serde(default = "default_db_min_connections")]
    pub db_min_connections: u32,
    #[serde(default = "default_db_connect_timeout_secs")]
    pub db_connect_timeout_secs: u64,
    #[serde(default = "default_mall_alert_interval_secs")]
    pub mall_alert_interval_secs: u64,
    #[serde(default = "default_stat_cache_ttl_secs")]
    pub stat_cache_ttl_secs: u64,
}

fn default_s3_region() -> String { "us-east-1".to_string() }
fn default_log_level() -> String { "info".to_string() }
fn default_log_format() -> String { "pretty".to_string() }
fn default_db_max_connections() -> u32 { 10 }
fn default_db_min_connections() -> u32 { 1 }
fn default_db_connect_timeout_secs() -> u64 { 30 }
fn default_mall_alert_interval_secs() -> u64 { 21600 }
fn default_stat_cache_ttl_secs() -> u64 { 300 }

impl Config {
    pub fn from_env() -> Result<Self, crate::BotError> {
        let cfg = envy::from_env::<Config>().map_err(|e| crate::BotError::Config(e.to_string()))?;

        // ── Required non-empty fields ────────────────────────────────────────
        if cfg.discord_token.trim().is_empty()
            || cfg.database_url.trim().is_empty()
            || cfg.s3_endpoint.trim().is_empty()
            || cfg.s3_access_key_id.trim().is_empty()
            || cfg.s3_secret_access_key.trim().is_empty()
            || cfg.s3_bucket_name.trim().is_empty()
            || cfg.s3_public_base_url.trim().is_empty()
        {
            return Err(crate::BotError::Config(
                "one or more required environment variables are empty \
                 (S3_PUBLIC_BASE_URL is required)"
                    .to_string(),
            ));
        }

        // ── S3_PUBLIC_BASE_URL must be publicly reachable ────────────────────
        // Discord fetches embed images directly from the internet.  A localhost
        // or private-network address will make every screenshot in every approval
        // and log embed show as a broken image.
        let base_lower = cfg.s3_public_base_url.to_ascii_lowercase();
        if base_lower.contains("localhost")
            || base_lower.contains("127.0.0.1")
            || base_lower.contains("::1")
            || base_lower.starts_with("http://10.")
            || base_lower.starts_with("http://192.168.")
            || base_lower.starts_with("http://172.")
        {
            return Err(crate::BotError::Config(
                "S3_PUBLIC_BASE_URL must be a publicly reachable URL — Discord cannot \
                 load images or links from localhost or a private-network address.\n\
                 \n\
                 Options:\n\
                 • Cloudflare R2 public bucket : https://<account>.r2.dev\n\
                 • Custom domain (R2 / CDN)    : https://cdn.example.com\n\
                 • MinIO behind nginx / Caddy  : https://minio.example.com\n\
                 • Local dev                   : ngrok http 9000 → put the ngrok URL here"
                    .to_string(),
            ));
        }

        if !cfg.s3_public_base_url.starts_with("https://") {
            tracing::warn!(
                s3_public_base_url = %cfg.s3_public_base_url,
                "S3_PUBLIC_BASE_URL does not use HTTPS — Discord may block mixed-content \
                 images in embeds. Use an HTTPS URL for production."
            );
        }

        Ok(cfg)
    }

    /// Build a publicly accessible URL for an S3 object key.
    ///
    /// Always uses `s3_public_base_url` — this field is required and validated
    /// at startup to be a non-localhost, publicly reachable address, so the
    /// returned URL is safe to embed in Discord messages.
    pub fn public_url_for_key(&self, key: &str) -> String {
        format!("{}/{}", self.s3_public_base_url.trim_end_matches('/'), key)
    }
}
