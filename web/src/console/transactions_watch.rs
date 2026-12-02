use std::time::Duration;

use laravel::console::{Console, command};
use laravel::task;

use crate::stats::{self, Reporter};
use crate::tracking;

/// Seconds between checks. Bitcoin blocks take minutes and Ethereum's 12s, so this is plenty.
const EVERY: Duration = Duration::from_secs(20);

/// Follow tracked transactions and tell their owners as they confirm.
#[command("transactions:watch", long_running)]
pub async fn watch(console: &mut Console) -> laravel::Result<u8> {
    let shutdown = console.trap_shutdown()?;

    console.info("Watching tracked transactions.");
    let mut reporter = Reporter::new("transactions", EVERY.as_secs());

    loop {
        if let Err(error) = tracking::check_unsettled().await {
            tracing::warn!(%error, "transaction check failed");
        }

        let (counters, gauges) = stats::chain_snapshot();
        if let Err(error) = reporter.report(&counters, gauges).await {
            tracing::warn!(%error, "could not record watcher stats");
        }

        task::select! {
            _ = task::sleep(EVERY) => {}
            _ = shutdown.wait() => return Ok(0),
        }
    }
}
