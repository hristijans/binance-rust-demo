use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{User, UserSetting, Watchlist};

const MAX_ENTRIES: usize = 50;

#[laravel::input]
#[validate(authenticated)]
pub struct Toggle {
    #[validate(required, regex(r"\A[A-Z0-9]{5,20}\z"))]
    symbol: String,
}

/// Adds the symbol to the user's watchlist, or removes it when it is already there.
pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<Toggle>) -> laravel::Result<Redirect> {
    let mut setting = UserSetting::for_user(&user).await?;
    let mut symbols = setting.watchlist.0.clone();

    if let Some(index) = symbols.iter().position(|symbol| *symbol == form.symbol) {
        symbols.remove(index);
    } else if symbols.len() < MAX_ENTRIES {
        symbols.push(form.symbol);
    }

    update!(setting {
        watchlist: Watchlist(symbols)
    })
    .await?;

    Ok(Redirect::back())
}
