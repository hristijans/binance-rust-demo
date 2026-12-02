use laravel::cache;
use laravel::http::Json;
use laravel::prelude::*;

use crate::binance;
use crate::market::{Candle, is_symbol};

#[laravel::query]
pub struct CandleQuery {
    #[validate(required, one_of("1m", "5m", "15m", "1h", "4h", "1d"))]
    interval: String,
}

/// History for the chart; live updates arrive over the `kline.{symbol}.{interval}` channel.
pub async fn index(
    Params(symbol): Params<String>,
    Query(query): Query<CandleQuery>,
) -> laravel::Result<Json<Vec<Candle>>> {
    laravel::abort_unless(is_symbol(&symbol), 404)?;

    let candles = cache::remember(
        &format!("candles:{symbol}:{}", query.interval),
        5.seconds(),
        async || binance::candles(&symbol, &query.interval, 300).await,
    )
    .await?;

    Ok(Json(candles))
}
