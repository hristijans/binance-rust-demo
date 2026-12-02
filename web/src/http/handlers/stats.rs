use laravel::http::Json;
use laravel::inertia::{self, Page};
use serde_json::Value;

pub async fn show() -> Page {
    inertia::render("Stats", inertia::props! {})
}

/// The numbers behind the page; it polls this every few seconds.
pub async fn data() -> laravel::Result<Json<Value>> {
    Ok(Json(crate::stats::overview().await?))
}
