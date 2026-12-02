use app::models::{PriceAlert, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn prices() -> serde_json::Value {
    json!([{ "symbol": "BTCUSDT", "price": "60000.00" }, { "symbol": "ETHUSDT", "price": "1600.00" }])
}

async fn alert(user: &User, direction: &str, target: f64) -> laravel::Result<PriceAlert> {
    create!(PriceAlert {
        user_id: user.id,
        symbol: "BTCUSDT",
        direction: direction,
        target_price: target
    })
    .await
}

#[laravel::test]
async fn an_alert_is_reached_in_its_direction_only(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let above = alert(&user, "above", 61000.0).await?;
    let below = alert(&user, "below", 59000.0).await?;

    assert!(!above.is_reached(60999.99) && above.is_reached(61000.0) && above.is_reached(70000.0));
    assert!(!below.is_reached(59000.01) && below.is_reached(59000.0) && below.is_reached(1.0));

    Ok(())
}

#[laravel::test]
async fn setting_an_alert_infers_the_direction_from_the_current_price(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("data-api.binance.vision/api/v3/ticker/price", prices());
    let user = User::factory().create().await?;

    app.post("/alerts")
        .acting_as(&user)
        .form([("symbol", "btcusdt"), ("price", "65000")])
        .await
        .assert_redirect();
    app.post("/alerts")
        .acting_as(&user)
        .form([("symbol", "ETHUSDT"), ("price", "1500")])
        .await
        .assert_redirect();

    let alerts = PriceAlert::query()
        .filter(PriceAlert::user_id.eq(user.id))
        .get()
        .await?;
    let find = |symbol: &str| alerts.iter().find(|alert| alert.symbol == symbol).unwrap();

    assert_eq!(
        (find("BTCUSDT").direction.as_str(), find("BTCUSDT").target_price),
        ("above", 65000.0)
    );
    assert_eq!(find("ETHUSDT").direction, "below");

    Ok(())
}

#[laravel::test]
async fn it_rejects_unknown_markets_and_pointless_prices(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("data-api.binance.vision/api/v3/ticker/price", prices());
    let user = User::factory().create().await?;

    for (symbol, price) in [
        ("NOPEUSDT", "10"),
        ("BTCUSDT", "60000"),
        ("BTCUSDT", "0"),
        ("BTCUSDT", "-5"),
    ] {
        app.post("/alerts")
            .acting_as(&user)
            .form([("symbol", symbol), ("price", price)])
            .await
            .assert_redirect();
    }

    assert_eq!(
        PriceAlert::query()
            .filter(PriceAlert::user_id.eq(user.id))
            .count()
            .await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn a_user_cannot_delete_someone_elses_alert(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let alert = alert(&owner, "above", 70000.0).await?;

    app.delete(format!("/alerts/{}", alert.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    assert!(PriceAlert::find(alert.id).await?.is_some());

    app.delete(format!("/alerts/{}", alert.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert!(PriceAlert::find(alert.id).await?.is_none());

    Ok(())
}
