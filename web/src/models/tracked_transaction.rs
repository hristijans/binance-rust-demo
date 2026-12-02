use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::chain::TxInfo;
use crate::models::User;

/// A transaction a user asked to follow until it settles.
#[model]
pub struct TrackedTransaction {
    pub id: i64,
    pub user_id: i64,
    pub chain: String,
    pub hash: String,
    pub status: String,
    pub confirmations: i64,
    pub block_height: Option<i64>,
    pub amount: f64,
    pub fee: Option<f64>,
    pub seen: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl TrackedTransaction {
    pub fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "chain": self.chain,
            "hash": self.hash,
            "status": self.status,
            "confirmations": self.confirmations,
            "block_height": self.block_height,
            "amount": self.amount,
            "fee": self.fee,
            "seen": self.seen,
            "explorer_url": crate::chain::Chain::parse(&self.chain).map(|chain| chain.explorer_url(&self.hash)),
        })
    }

    /// Whether the chain's latest answer differs from what was stored.
    pub fn differs_from(&self, info: &TxInfo) -> bool {
        !self.seen || self.status != info.status.as_str() || self.confirmations != info.confirmations as i64
    }
}
