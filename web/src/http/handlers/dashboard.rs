use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::market::INTERVALS;
use crate::models::{User, UserSetting};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let setting = UserSetting::for_user(&user).await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            settings => setting.summary(),
            intervals => INTERVALS,
        },
    ))
}
