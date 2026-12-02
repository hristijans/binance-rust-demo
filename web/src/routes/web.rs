use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    alerts, assets, candles, chart_subscriptions, conversions, dashboard, pulse, registration, session, settings,
    stats, transaction_lookups, transactions, watchlist, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
        route.get("/register", registration::create);
        route.post("/register", registration::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", session::destroy);

        route.get("/settings", settings::edit);
        route.put("/settings", settings::update);
        route.get("/stats", stats::show);
        route.get("/stats/data", stats::data);
        route.post("/watchlist", watchlist::store);

        route.get("/transactions", transactions::index);
        route.post("/transactions", transactions::store);
        route.delete("/transactions/{id}", transactions::destroy);
        route.get("/transactions/lookup", transaction_lookups::show);

        route.get("/alerts", alerts::index);
        route.post("/alerts", alerts::store);
        route.delete("/alerts/{id}", alerts::destroy);

        route.get("/charts/{symbol}/candles", candles::index);
        route.post("/charts/{symbol}/subscription", chart_subscriptions::store);

        route.get("/pulse", pulse::show);
        route.get("/convert", conversions::show);
        route.get("/convert/assets", assets::index);
    });

    route.fallback(async || laravel::abort(404));
}
