//! Binance's public REST market data. No API key needed.
use std::collections::HashMap;

use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::Value;

use crate::market::Candle;

const REST: &str = "https://data-api.binance.vision/api/v3";

pub async fn candles(symbol: &str, interval: &str, limit: u16) -> laravel::Result<Vec<Candle>> {
    let rows: Vec<Vec<Value>> = client::get(format!("{REST}/klines"))
        .query([
            ("symbol", symbol),
            ("interval", interval),
            ("limit", &limit.to_string()),
        ])
        .timeout(10.seconds())
        .ensure_successful()
        .await?
        .json()?;

    Ok(rows.iter().filter_map(|row| Candle::from_rest_row(row)).collect())
}

#[derive(Deserialize)]
struct PriceRow {
    symbol: String,
    price: String,
}

/// The latest price of every market, keyed by symbol.
pub async fn prices() -> laravel::Result<HashMap<String, f64>> {
    let rows: Vec<PriceRow> = client::get(format!("{REST}/ticker/price"))
        .timeout(10.seconds())
        .ensure_successful()
        .await?
        .json()?;

    Ok(rows
        .into_iter()
        .filter_map(|row| Some((row.symbol, row.price.parse().ok()?)))
        .collect())
}

/// `prices()`, shared for a few seconds so busy pages don't hit Binance on every request.
pub async fn cached_prices() -> laravel::Result<HashMap<String, f64>> {
    cache::remember("binance:prices", 5.seconds(), async || prices().await).await
}
