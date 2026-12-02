use laravel::http::Json;
use laravel::prelude::*;

use crate::binance;
use crate::market::{self, Conversion};

#[laravel::query]
pub struct ConversionQuery {
    #[validate(required, regex(r"\A[A-Z0-9]{2,10}\z"))]
    from: String,
    #[validate(required, regex(r"\A[A-Z0-9]{2,10}\z"))]
    to: String,
    #[default = 1.0]
    #[validate(min_value(0))]
    amount: f64,
}

pub async fn show(Query(query): Query<ConversionQuery>) -> laravel::Result<Json<Conversion>> {
    let prices = binance::cached_prices().await?;

    let conversion = market::convert(&prices, &query.from, &query.to, query.amount).or_abort(404)?;

    Ok(Json(conversion))
}
