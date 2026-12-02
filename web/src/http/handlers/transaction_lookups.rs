use laravel::cache;
use laravel::http::Json;
use laravel::prelude::*;

use crate::chain::{self, Chain, TxInfo};

#[laravel::query]
pub struct Lookup {
    #[validate(required, regex(r"\A(0x)?[0-9a-fA-F]{64}\z"))]
    hash: String,
}

/// Looks a hash up on Bitcoin or Ethereum, whichever its shape says, without tracking it.
pub async fn show(Query(query): Query<Lookup>) -> laravel::Result<Json<TxInfo>> {
    let hash = query.hash.to_lowercase();
    let chain = Chain::detect(&hash).or_abort(404)?;

    let info = cache::remember(&format!("tx:{}:{hash}", chain.as_str()), 10.seconds(), async || {
        chain::lookup(chain, &hash).await
    })
    .await?;

    Ok(Json(info.or_abort(404)?))
}
