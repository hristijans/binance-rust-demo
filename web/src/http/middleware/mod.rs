mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Counts requests, their outcomes and how long they took, for the stats page.
#[middleware]
pub async fn record_stats(request: Request, next: Next) -> Response {
    // Don't count the stats page's own polling, or it would be most of a quiet server's traffic.
    let own_polling = request.path() == "/stats/data";
    let started = std::time::Instant::now();
    crate::stats::add(&crate::stats::HTTP.in_flight, 1);

    let response = next.run(request).await;

    crate::stats::HTTP
        .in_flight
        .fetch_sub(1, std::sync::atomic::Ordering::Relaxed);
    if !own_polling {
        crate::stats::record_request(response.status().as_u16(), started.elapsed());
    }
    response
}
