use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Tell a user when a market crosses a price. `direction` is `above` or `below`, worked out from the price at creation.
#[model]
pub struct PriceAlert {
    pub id: i64,
    pub user_id: i64,
    pub symbol: String,
    pub direction: String,
    pub target_price: f64,
    pub triggered_at: Option<Timestamp>,
    pub triggered_price: Option<f64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl PriceAlert {
    /// Whether the market price has reached the target in the alert's direction.
    pub fn is_reached(&self, price: f64) -> bool {
        match self.direction.as_str() {
            "above" => price >= self.target_price,
            _ => price <= self.target_price,
        }
    }

    pub fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "symbol": self.symbol,
            "direction": self.direction,
            "target_price": self.target_price,
            "triggered_at": self.triggered_at,
            "triggered_price": self.triggered_price,
        })
    }
}
