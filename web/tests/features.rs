use app::models::{ChartSubscription, User, UserSetting};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_creates_default_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/dashboard").acting_as(&user).await.assert_ok();

    let setting = UserSetting::for_user(&user).await?;
    assert_eq!(setting.watchlist.0, ["BTCUSDT", "ETHUSDT"]);
    assert_eq!(setting.chart_interval, "15m");
    assert_eq!(setting.home_currency, "EUR");

    Ok(())
}

#[laravel::test]
async fn posting_a_symbol_toggles_it_on_the_watchlist(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/watchlist")
        .acting_as(&user)
        .form([("symbol", "SOLUSDT")])
        .await
        .assert_redirect();
    assert!(
        UserSetting::for_user(&user)
            .await?
            .watchlist
            .0
            .contains(&"SOLUSDT".to_string())
    );

    app.post("/watchlist")
        .acting_as(&user)
        .form([("symbol", "SOLUSDT")])
        .await
        .assert_redirect();
    assert!(
        !UserSetting::for_user(&user)
            .await?
            .watchlist
            .0
            .contains(&"SOLUSDT".to_string())
    );

    Ok(())
}

#[laravel::test]
async fn a_user_can_save_their_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings")
        .acting_as(&user)
        .form([("chart_interval", "1h"), ("home_currency", "usd")])
        .await
        .assert_redirect();

    let setting = UserSetting::for_user(&user).await?;
    assert_eq!(
        (setting.chart_interval.as_str(), setting.home_currency.as_str()),
        ("1h", "USD")
    );

    Ok(())
}

#[laravel::test]
async fn settings_reject_an_unknown_interval(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings")
        .acting_as(&user)
        .form([("chart_interval", "3s"), ("home_currency", "EUR")])
        .await
        .assert_redirect();

    assert_eq!(UserSetting::for_user(&user).await?.chart_interval, "15m");

    Ok(())
}

#[laravel::test]
async fn opening_a_chart_registers_one_renewable_subscription(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..2 {
        app.post("/charts/BTCUSDT/subscription")
            .acting_as(&user)
            .form([("interval", "1m")])
            .await
            .assert_status(204);
    }

    let subscriptions = ChartSubscription::query().get().await?;
    assert_eq!(subscriptions.len(), 1);
    assert!(subscriptions[0].expires_at.is_future());

    Ok(())
}

#[laravel::test]
async fn chart_routes_reject_bad_symbols_and_guests(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/charts/bad-symbol/subscription")
        .acting_as(&user)
        .form([("interval", "1m")])
        .await
        .assert_not_found();

    app.get("/charts/BTCUSDT/candles?interval=1m")
        .await
        .assert_redirect_to("/login");

    Ok(())
}
