use app::models::{TrackedTransaction, User};
use app::tracking;
use laravel::broadcast;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const BTC_HASH: &str = "7dca49f5cd1aa5fd92fce23c1f3649da32fff80bf1fc81bae8d3623854c9248d";
const BTC_BLOCK: u64 = 978523;

fn btc_tx() -> Value {
    serde_json::from_str(include_str!("fixtures/btc_tx.json")).unwrap()
}

fn fake_bitcoin(tip: u64) -> impl Sized {
    client::fake()
        .with("mempool.space/api/tx/*", btc_tx())
        .with("mempool.space/api/blocks/tip/height", tip.to_string())
}

#[laravel::test]
async fn the_lookup_endpoint_finds_a_transaction_by_its_hash(app: Application) -> laravel::Result<()> {
    let _http = fake_bitcoin(BTC_BLOCK + 1);
    let user = User::factory().create().await?;

    let response = app
        .get(format!("/transactions/lookup?hash={BTC_HASH}"))
        .acting_as(&user)
        .await;

    response
        .assert_ok()
        .assert_json_path("chain", "btc")
        .assert_json_path("confirmations", 2);

    Ok(())
}

#[laravel::test]
async fn the_lookup_endpoint_rejects_junk_and_unknown_hashes(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "mempool.space/api/tx/*",
            client::response().status(404).body("Transaction not found"),
        )
        .with("mempool.space/api/blocks/tip/height", "978525");
    let user = User::factory().create().await?;

    app.get("/transactions/lookup?hash=not-a-hash")
        .acting_as(&user)
        .await
        .assert_status(400);
    app.get(format!("/transactions/lookup?hash={}", "0".repeat(64)))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn tracking_a_transaction_stores_where_it_stands(app: Application) -> laravel::Result<()> {
    let _http = fake_bitcoin(BTC_BLOCK);
    let user = User::factory().create().await?;

    app.post("/transactions")
        .acting_as(&user)
        .form([("hash", BTC_HASH)])
        .await
        .assert_redirect();

    let tracked = TrackedTransaction::query()
        .filter(TrackedTransaction::user_id.eq(user.id))
        .get()
        .await?;
    assert_eq!(tracked.len(), 1);
    assert_eq!(
        (
            tracked[0].chain.as_str(),
            tracked[0].status.as_str(),
            tracked[0].confirmations,
            tracked[0].seen
        ),
        ("btc", "confirming", 1, true)
    );

    // The same hash twice is refused.
    app.post("/transactions")
        .acting_as(&user)
        .form([("hash", BTC_HASH)])
        .await
        .assert_redirect();
    assert_eq!(
        TrackedTransaction::query()
            .filter(TrackedTransaction::user_id.eq(user.id))
            .count()
            .await?,
        1
    );

    Ok(())
}

#[laravel::test]
async fn the_watcher_records_and_announces_each_change_once(_app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let user = User::factory().create().await?;
    let tracked = create!(TrackedTransaction {
        user_id: user.id,
        chain: "btc",
        hash: BTC_HASH,
        status: "pending",
        confirmations: 0,
        amount: 0.0,
        seen: false,
    })
    .await?;

    // 1 confirmation: the transaction has just been mined.
    let http = fake_bitcoin(BTC_BLOCK);
    tracking::check_unsettled().await?;
    drop(http);

    let stored = TrackedTransaction::find(tracked.id).await?.unwrap();
    assert_eq!(
        (stored.status.as_str(), stored.confirmations, stored.seen),
        ("confirming", 1, true)
    );
    assert!(stored.amount > 0.0 && stored.fee.is_some());
    let updates = broadcasts.broadcast_named("TransactionUpdated");
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].channels, [format!("private-users.{}", user.id)]);
    assert_eq!(updates[0].payload["status"], "confirming");

    // Nothing moved: no new announcement.
    let http = fake_bitcoin(BTC_BLOCK);
    tracking::check_unsettled().await?;
    drop(http);
    assert_eq!(broadcasts.broadcast_named("TransactionUpdated").len(), 1);

    // Two blocks later it settles, and then it is no longer polled.
    let http = fake_bitcoin(BTC_BLOCK + 2);
    tracking::check_unsettled().await?;
    assert_eq!(TrackedTransaction::find(tracked.id).await?.unwrap().status, "final");
    assert_eq!(broadcasts.broadcast_named("TransactionUpdated").len(), 2);

    tracking::check_unsettled().await?;
    assert_eq!(broadcasts.broadcast_named("TransactionUpdated").len(), 2);
    drop(http);

    Ok(())
}

#[laravel::test]
async fn a_user_cannot_untrack_someone_elses_transaction(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let tracked = create!(TrackedTransaction {
        user_id: owner.id,
        chain: "btc",
        hash: BTC_HASH,
        status: "pending",
        confirmations: 0,
        amount: 0.0,
        seen: false,
    })
    .await?;

    app.delete(format!("/transactions/{}", tracked.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.delete(format!("/transactions/{}", tracked.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    Ok(())
}
