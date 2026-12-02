//! Polls the chains for transactions users are tracking, and tells their owners when something changes.
use std::collections::HashSet;

use laravel::broadcast;
use laravel::model::update;
use laravel::prelude::*;
use laravel::task;

use crate::chain::{self, Chain, TxInfo};
use crate::models::TrackedTransaction;
use crate::stats::{self, CHAIN};

/// Simultaneous lookups against the public explorers and node.
const CONCURRENCY: usize = 4;
/// A transaction nobody has settled after this long is no longer worth polling.
const GIVE_UP_AFTER_DAYS: i64 = 3;

type Key = (Chain, String);

/// Looks up every unsettled tracked transaction once and records and announces any change.
pub async fn check_unsettled() -> laravel::Result<()> {
    let started = std::time::Instant::now();
    let result = poll().await;

    stats::add(&CHAIN.polls, 1);
    stats::set(&CHAIN.last_poll_ms, started.elapsed().as_millis() as u64);
    stats::set(&CHAIN.last_poll_at_ms, stats::now_ms());
    result
}

async fn poll() -> laravel::Result<()> {
    let cutoff = laravel::now().minus(GIVE_UP_AFTER_DAYS.days());

    let unsettled: Vec<TrackedTransaction> = TrackedTransaction::query()
        .filter(TrackedTransaction::created_at.gt(cutoff))
        .limit(500)
        .get()
        .await?
        .into_iter()
        .filter(|tx| chain::TxStatus::parse(&tx.status).is_some_and(|status| !status.is_done()))
        .collect();

    // Several users may follow the same transaction, so look each one up once.
    let keys: HashSet<Key> = unsettled
        .iter()
        .filter_map(|tx| Some((Chain::parse(&tx.chain)?, tx.hash.clone())))
        .collect();

    stats::set(&CHAIN.unsettled, unsettled.len() as u64);

    let answers = task::map(keys, CONCURRENCY, async |(chain, hash): Key| {
        let answer = chain::lookup(chain, &hash).await;
        stats::add(&CHAIN.lookups, 1);
        if answer.is_err() {
            stats::add(&CHAIN.lookup_failures, 1);
        }
        Ok::<_, laravel::Error>(((chain, hash), answer))
    })
    .await?;

    for mut tracked in unsettled {
        let Some(chain) = Chain::parse(&tracked.chain) else {
            continue;
        };
        let Some((_, answer)) = answers
            .iter()
            .find(|((c, hash), _)| *c == chain && *hash == tracked.hash)
        else {
            continue;
        };

        match answer {
            Ok(Some(info)) if tracked.differs_from(info) => apply(&mut tracked, info).await?,
            Ok(_) => {}
            Err(error) => tracing::warn!(%error, hash = %tracked.hash, "could not look up transaction"),
        }
    }

    Ok(())
}

async fn apply(tracked: &mut TrackedTransaction, info: &TxInfo) -> laravel::Result<()> {
    update!(tracked {
        status: info.status.as_str(),
        confirmations: info.confirmations as i64,
        block_height: info.block_height.map(|height| height as i64),
        amount: info.amount,
        fee: info.fee,
        seen: true,
    })
    .await?;

    stats::add(&CHAIN.updates_sent, 1);

    if let Err(error) = broadcast::private(format!("users.{}", tracked.user_id))
        .send_now("TransactionUpdated", tracked.summary())
        .await
    {
        tracing::warn!(%error, "could not publish transaction update");
    }

    Ok(())
}
