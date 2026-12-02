use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::market::INTERVALS;
use crate::models::{User, UserSetting};

#[laravel::input]
#[validate(authenticated)]
pub struct Settings {
    #[validate(required, one_of("1m", "5m", "15m", "1h", "4h", "1d"))]
    chart_interval: String,
    #[transform(uppercase)]
    #[validate(required, regex(r"\A[A-Z0-9]{2,10}\z"))]
    home_currency: String,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let setting = UserSetting::for_user(&user).await?;

    Ok(inertia::render(
        "Settings",
        props! { settings => setting.summary(), intervals => INTERVALS },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<Settings>,
) -> laravel::Result<Redirect> {
    let mut setting = UserSetting::for_user(&user).await?;

    update!(setting {
        chart_interval: form.chart_interval,
        home_currency: form.home_currency
    })
    .await?;

    Ok(Redirect::back().with("status", "Settings saved."))
}
