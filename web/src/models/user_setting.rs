use laravel::db;
use laravel::model::{BelongsTo, create, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Symbols a user follows. Stored as JSON so it can grow without a new table.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, db::Json)]
pub struct Watchlist(pub Vec<String>);

#[model]
pub struct UserSetting {
    pub id: i64,
    pub user_id: i64,
    #[default]
    pub watchlist: Watchlist,
    #[default]
    pub chart_interval: String,
    #[default]
    pub home_currency: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl UserSetting {
    /// The user's settings, created with the column defaults on first use.
    pub async fn for_user(user: &User) -> laravel::Result<Self> {
        Self::first_or_create(Self::user_id.eq(user.id), create!(UserSetting { user_id: user.id, .. })).await
    }
}

impl UserSetting {
    /// What the browser needs to know about the settings.
    pub fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "watchlist": self.watchlist.0,
            "chart_interval": self.chart_interval,
            "home_currency": self.home_currency,
        })
    }
}
