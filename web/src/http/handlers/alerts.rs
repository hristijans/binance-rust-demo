use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::binance;
use crate::models::{PriceAlert, User};

/// Keeps a forgotten tab from piling up alerts that the relay has to watch.
const MAX_ACTIVE: usize = 20;

#[laravel::input]
#[validate(authenticated)]
pub struct NewAlert {
    #[transform(uppercase)]
    #[validate(required, regex(r"\A[A-Z0-9]{5,20}\z"))]
    symbol: String,
    #[validate(required, min_value(0))]
    price: f64,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let alerts = PriceAlert::query()
        .filter(PriceAlert::user_id.eq(user.id))
        .get()
        .await?;

    let (triggered, active): (Vec<_>, Vec<_>) = alerts.iter().partition(|alert| alert.triggered_at.is_some());

    Ok(inertia::render(
        "Alerts",
        props! {
            active => active.iter().map(|alert| alert.summary()).collect::<Vec<_>>(),
            triggered => triggered.iter().rev().take(20).map(|alert| alert.summary()).collect::<Vec<_>>(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewAlert>,
) -> laravel::Result<Redirect> {
    let prices = binance::cached_prices().await?;

    let Some(&current) = prices.get(&form.symbol) else {
        invalid!(symbol => "Binance has no market with that name.");
    };

    if !form.price.is_finite() || form.price <= 0.0 {
        invalid!(price => "Enter a price above zero.");
    }

    if form.price == current {
        invalid!(price => "The market is already at that price.");
    }

    let active = PriceAlert::query()
        .filter(PriceAlert::user_id.eq(user.id) & PriceAlert::triggered_at.is_null())
        .count()
        .await?;

    if active as usize >= MAX_ACTIVE {
        invalid!(symbol => "You can have up to 20 active alerts. Remove one first.");
    }

    create!(PriceAlert {
        user_id: user.id,
        symbol: &form.symbol,
        direction: if form.price > current { "above" } else { "below" },
        target_price: form.price,
    })
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!(
            "Alert set: {} {} {}.",
            form.symbol,
            if form.price > current { "above" } else { "below" },
            form.price
        ),
    ))
}

/// Only the owner's alerts are visible: anything else is a 404.
pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let alert = PriceAlert::first_where(PriceAlert::id.eq(id) & PriceAlert::user_id.eq(user.id))
        .await?
        .or_abort(404)?;

    alert.delete().await?;

    Ok(Redirect::back())
}
