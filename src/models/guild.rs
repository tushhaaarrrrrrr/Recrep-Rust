use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct GuildConfigRow {
    pub guild_id: i64,
    pub approval_channel_id: Option<i64>,
    pub recruitment_channel_id: Option<i64>,
    pub progress_channel_id: Option<i64>,
    pub invoice_channel_id: Option<i64>,
    pub mall_shop_channel_id: Option<i64>,
    pub mall_shop_alert_channel_id: Option<i64>,
    pub supplier_channel_id: Option<i64>,
    pub demolition_channel_id: Option<i64>,
    pub eviction_channel_id: Option<i64>,
    pub scroll_channel_id: Option<i64>,
    pub community_guild_id: Option<i64>,
    pub player_role_id: Option<i64>,
}
