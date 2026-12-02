//! The market-pulse panel: sentiment, trending coins and Bitcoin network fees, from three free public APIs.
use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;
use laravel::task;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const FEAR_GREED: &str = "https://api.alternative.me/fng/?limit=1";
const TRENDING: &str = "https://api.coingecko.com/api/v3/search/trending";
const BTC_FEES: &str = "https://mempool.space/api/v1/fees/recommended";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FearGreed {
    /// 0 (extreme fear) to 100 (extreme greed).
    pub value: u8,
    pub label: String,
}

impl FearGreed {
    pub fn from_json(body: &Value) -> Option<Self> {
        let latest = body["data"].as_array()?.first()?;

        Some(Self {
            value: latest["value"].as_str()?.parse().ok()?,
            label: latest["value_classification"].as_str()?.to_string(),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trending {
    pub symbol: String,
    pub name: String,
    pub market_cap_rank: Option<u32>,
    /// 24h change in percent, in USD.
    pub change: Option<f64>,
}

impl Trending {
    pub fn list_from_json(body: &Value, limit: usize) -> Vec<Self> {
        body["coins"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|coin| {
                let item = &coin["item"];

                Some(Self {
                    symbol: item["symbol"].as_str()?.to_uppercase(),
                    name: item["name"].as_str()?.to_string(),
                    market_cap_rank: item["market_cap_rank"].as_u64().map(|rank| rank as u32),
                    change: item["data"]["price_change_percentage_24h"]["usd"].as_f64(),
                })
            })
            .take(limit)
            .collect()
    }
}

/// Recommended Bitcoin fees in sat/vB.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fees {
    pub fastest: u64,
    pub half_hour: u64,
    pub hour: u64,
    pub economy: u64,
}

impl Fees {
    pub fn from_json(body: &Value) -> Option<Self> {
        Some(Self {
            fastest: body["fastestFee"].as_u64()?,
            half_hour: body["halfHourFee"].as_u64()?,
            hour: body["hourFee"].as_u64()?,
            economy: body["economyFee"].as_u64()?,
        })
    }
}

/// Every part is optional: one source being down or rate limited must not blank the panel.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Pulse {
    pub fear_greed: Option<FearGreed>,
    pub trending: Option<Vec<Trending>>,
    pub fees: Option<Fees>,
}

pub async fn fetch() -> Pulse {
    let (fear_greed, trending, fees) = task::join!(
        cached("pulse:fear-greed", 1.hour(), FEAR_GREED, FearGreed::from_json),
        cached("pulse:trending", 5.minutes(), TRENDING, |body| Some(
            Trending::list_from_json(body, 7)
        )),
        cached("pulse:fees", 30.seconds(), BTC_FEES, Fees::from_json),
    );

    Pulse {
        fear_greed,
        trending,
        fees,
    }
}

/// Fetches and parses one source, remembering the result. Failures are logged and become `None`, and are not cached.
async fn cached<T>(key: &str, ttl: laravel::time::Span, url: &str, parse: fn(&Value) -> Option<T>) -> Option<T>
where
    T: Serialize + serde::de::DeserializeOwned + Send + Sync,
{
    let result = cache::remember(key, ttl, async || {
        let response = client::get(url).timeout(8.seconds()).ensure_successful().await?;
        let body: Value = response.json()?;

        parse(&body).ok_or_else(|| laravel::abort_with(502, format!("unexpected response from {url}")))
    })
    .await;

    match result {
        Ok(value) => Some(value),
        Err(error) => {
            tracing::warn!(%error, key, "pulse source unavailable");
            None
        }
    }
}
