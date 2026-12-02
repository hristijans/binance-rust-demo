use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::chain::{self, Chain, TxStatus};
use crate::models::{TrackedTransaction, User};

const MAX_TRACKED: usize = 25;

#[laravel::input]
#[validate(authenticated)]
pub struct Track {
    #[transform(lowercase)]
    #[validate(required, regex(r"\A(0x)?[0-9a-f]{64}\z"))]
    hash: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut tracked = TrackedTransaction::query()
        .filter(TrackedTransaction::user_id.eq(user.id))
        .get()
        .await?;
    tracked.sort_by_key(|tx| std::cmp::Reverse(tx.id));

    Ok(inertia::render(
        "Transactions",
        props! { tracked => tracked.iter().map(|tx| tx.summary()).collect::<Vec<_>>() },
    ))
}

pub async fn store(Authenticated(user): Authenticated<User>, Valid(form): Valid<Track>) -> laravel::Result<Redirect> {
    let Some(chain) = Chain::detect(&form.hash) else {
        invalid!(hash => "That is not a Bitcoin or Ethereum transaction hash.");
    };

    let existing = TrackedTransaction::query()
        .filter(TrackedTransaction::user_id.eq(user.id))
        .get()
        .await?;

    if existing
        .iter()
        .any(|tx| tx.chain == chain.as_str() && tx.hash == form.hash)
    {
        invalid!(hash => "You are already tracking this transaction.");
    }

    if existing.len() >= MAX_TRACKED {
        invalid!(hash => "You can track up to 25 transactions. Remove one first.");
    }

    // A hash the network doesn't know yet is still tracked: it may have only just been broadcast.
    let info = chain::lookup(chain, &form.hash).await?;

    create!(TrackedTransaction {
        user_id: user.id,
        chain: chain.as_str(),
        hash: &form.hash,
        status: info.as_ref().map_or(TxStatus::Pending, |info| info.status).as_str(),
        confirmations: info.as_ref().map_or(0, |info| info.confirmations as i64),
        block_height: info
            .as_ref()
            .and_then(|info| info.block_height)
            .map(|height| height as i64),
        amount: info.as_ref().map_or(0.0, |info| info.amount),
        fee: info.as_ref().and_then(|info| info.fee),
        seen: info.is_some(),
    })
    .await?;

    Ok(Redirect::back().with("status", "Tracking started. You will be notified as it confirms."))
}

/// Only the owner's rows are visible: anything else is a 404.
pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let tracked =
        TrackedTransaction::first_where(TrackedTransaction::id.eq(id) & TrackedTransaction::user_id.eq(user.id))
            .await?
            .or_abort(404)?;

    tracked.delete().await?;

    Ok(Redirect::back())
}
