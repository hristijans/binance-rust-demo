use laravel::http::Json;

use crate::pulse::{self, Pulse};

pub async fn show() -> Json<Pulse> {
    Json(pulse::fetch().await)
}
