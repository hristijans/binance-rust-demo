use app::pulse::{self, FearGreed, Fees, Trending};
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::Value;

fn fixture(json: &str) -> Value {
    serde_json::from_str(json).unwrap()
}

#[test]
fn it_reads_the_fear_and_greed_index() {
    let index = FearGreed::from_json(&fixture(include_str!("fixtures/fear_greed.json"))).unwrap();

    assert_eq!((index.value, index.label.as_str()), (12, "Extreme Fear"));
    assert!(FearGreed::from_json(&fixture(r#"{"data":[]}"#)).is_none());
}

#[test]
fn it_reads_trending_coins_in_order_and_respects_the_limit() {
    let body = fixture(include_str!("fixtures/trending.json"));

    let coins = Trending::list_from_json(&body, 2);

    assert_eq!(coins.len(), 2);
    assert_eq!(coins[0].symbol, "RITUAL");
    assert_eq!(coins[0].market_cap_rank, Some(98));
    assert!(coins[0].change.unwrap() > 0.0);
    assert!(Trending::list_from_json(&fixture("{}"), 5).is_empty());
}

#[test]
fn it_reads_bitcoin_fee_estimates() {
    let fees = Fees::from_json(&fixture(include_str!("fixtures/btc_fees.json"))).unwrap();

    assert_eq!((fees.fastest, fees.economy), (1, 1));
}

#[laravel::test]
async fn one_source_failing_does_not_blank_the_others(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("alternative.me/*", fixture(include_str!("fixtures/fear_greed.json")))
        .with("coingecko.com/*", client::response().status(429).body("rate limited"))
        .with("mempool.space/*", fixture(include_str!("fixtures/btc_fees.json")));

    let pulse = pulse::fetch().await;

    assert_eq!(pulse.fear_greed.unwrap().value, 12);
    assert!(pulse.trending.is_none());
    assert!(pulse.fees.is_some());

    Ok(())
}
