use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;

use crate::market::is_symbol;
use crate::models::ChartSubscription;

#[laravel::input]
#[validate(authenticated)]
pub struct Subscription {
    #[validate(required, one_of("1m", "5m", "15m", "1h", "4h", "1d"))]
    interval: String,
}

/// Tells the stream relay someone is looking at this chart. Open charts renew it every 30 seconds.
pub async fn store(Params(symbol): Params<String>, Valid(form): Valid<Subscription>) -> laravel::Result<NoContent> {
    laravel::abort_unless(is_symbol(&symbol), 404)?;

    let expires_at = laravel::now().plus(90.seconds());

    ChartSubscription::update_or_create(
        ChartSubscription::symbol.eq(&symbol) & ChartSubscription::interval.eq(&form.interval),
        create!(ChartSubscription {
            symbol: &symbol,
            interval: &form.interval,
            expires_at: expires_at
        }),
    )
    .await?;

    Ok(NoContent)
}
