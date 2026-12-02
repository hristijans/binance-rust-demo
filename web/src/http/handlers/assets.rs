use laravel::cache;
use laravel::http::Json;
use laravel::prelude::*;

use crate::binance;
use crate::market;

/// Every asset Binance trades, for the converter's pickers.
pub async fn index() -> laravel::Result<Json<Vec<String>>> {
    let assets = cache::remember("binance:assets", 10.minutes(), async || {
        Ok(market::assets(&binance::prices().await?))
    })
    .await?;

    Ok(Json(assets))
}
