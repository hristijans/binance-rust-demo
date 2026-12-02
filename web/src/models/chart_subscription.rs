use laravel::model::model;
use laravel::time::Timestamp;

/// A chart someone has open. The stream relay follows the symbol until `expires_at` passes.
#[model]
pub struct ChartSubscription {
    pub id: i64,
    pub symbol: String,
    pub interval: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
