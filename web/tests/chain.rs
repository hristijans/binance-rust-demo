use app::chain::{Chain, TxInfo, TxStatus, lookup};
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn btc_tx() -> Value {
    serde_json::from_str(include_str!("fixtures/btc_tx.json")).unwrap()
}

fn eth_tx() -> Value {
    serde_json::from_str::<Value>(include_str!("fixtures/eth_tx.json")).unwrap()["result"].clone()
}

fn eth_receipt() -> Value {
    serde_json::from_str::<Value>(include_str!("fixtures/eth_receipt.json")).unwrap()["result"].clone()
}

const BTC_BLOCK: u64 = 978523;
const ETH_BLOCK: u64 = 0x1950bc1;

#[test]
fn it_detects_the_chain_from_the_hash() {
    let btc = "7dca49f5cd1aa5fd92fce23c1f3649da32fff80bf1fc81bae8d3623854c9248d";
    let eth = format!("0x{btc}");

    assert_eq!(Chain::detect(btc), Some(Chain::Btc));
    assert_eq!(Chain::detect(&eth), Some(Chain::Eth));
    assert_eq!(Chain::detect("0x1234"), None);
    assert_eq!(Chain::detect(&format!("{btc}zz")), None);
    assert!(!Chain::Eth.is_hash(btc));
    assert!(!Chain::Btc.is_hash(&eth));
}

#[test]
fn a_bitcoin_transaction_counts_confirmations_from_the_tip() {
    let one = TxInfo::from_btc(&btc_tx(), BTC_BLOCK).unwrap();
    assert_eq!((one.confirmations, one.status), (1, TxStatus::Confirming));
    assert_eq!(one.block_height, Some(BTC_BLOCK));
    assert_eq!(one.fee, Some(0.000357));
    assert_eq!(one.to.len(), 5);
    assert_eq!(
        one.from,
        ["bc1q30pp9aghcg8hfzjzp0fx346ycujx3t97r97pcu5u6slcyre0krtq5vwwvw"]
    );

    let settled = TxInfo::from_btc(&btc_tx(), BTC_BLOCK + 2).unwrap();
    assert_eq!((settled.confirmations, settled.status), (3, TxStatus::Final));
}

#[test]
fn an_unconfirmed_bitcoin_transaction_is_pending() {
    let mut tx = btc_tx();
    tx["status"] = json!({ "confirmed": false });

    let info = TxInfo::from_btc(&tx, BTC_BLOCK).unwrap();

    assert_eq!(
        (info.confirmations, info.status, info.block_height),
        (0, TxStatus::Pending, None)
    );
}

#[test]
fn an_ethereum_transaction_settles_after_twelve_confirmations() {
    let confirming = TxInfo::from_eth(&eth_tx(), &eth_receipt(), ETH_BLOCK + 10).unwrap();
    assert_eq!(
        (confirming.confirmations, confirming.status),
        (11, TxStatus::Confirming)
    );

    let settled = TxInfo::from_eth(&eth_tx(), &eth_receipt(), ETH_BLOCK + 11).unwrap();
    assert_eq!((settled.confirmations, settled.status), (12, TxStatus::Final));
    assert_eq!(
        settled.to[0].address.as_deref(),
        Some("0x0000000aa232009084bd71a5797d089aa4edfad4")
    );
    // 0x876d gas at 0x430d60b wei each.
    assert!((settled.fee.unwrap() - 0x876d as f64 * 0x430d60b as f64 / 1e18).abs() < 1e-15);
}

#[test]
fn a_reverted_ethereum_transaction_has_failed() {
    let mut receipt = eth_receipt();
    receipt["status"] = json!("0x0");

    let info = TxInfo::from_eth(&eth_tx(), &receipt, ETH_BLOCK + 1).unwrap();

    assert_eq!(info.status, TxStatus::Failed);
    assert!(info.status.is_done());
}

#[test]
fn a_pending_ethereum_transaction_has_no_block_or_receipt() {
    let mut tx = eth_tx();
    tx["blockNumber"] = Value::Null;
    tx["blockTimestamp"] = Value::Null;

    let info = TxInfo::from_eth(&tx, &Value::Null, ETH_BLOCK).unwrap();

    assert_eq!(
        (info.status, info.confirmations, info.block_height, info.fee),
        (TxStatus::Pending, 0, None, None)
    );
}

#[test]
fn large_ethereum_values_do_not_overflow() {
    let mut tx = eth_tx();
    // 2^70 wei, about 1,180 ETH: far past u64.
    tx["value"] = json!("0x400000000000000000");

    let info = TxInfo::from_eth(&tx, &eth_receipt(), ETH_BLOCK).unwrap();

    assert!((info.amount - 2f64.powi(70) / 1e18).abs() < 1e-6);
}

#[laravel::test]
async fn it_looks_up_a_bitcoin_transaction(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("mempool.space/api/tx/*", btc_tx())
        .with("mempool.space/api/blocks/tip/height", "978525");

    let hash = btc_tx()["txid"].as_str().unwrap().to_string();
    let info = lookup(Chain::Btc, &hash).await?.expect("found");

    assert_eq!((info.confirmations, info.status), (3, TxStatus::Final));

    Ok(())
}

#[laravel::test]
async fn an_unknown_bitcoin_hash_is_not_found_rather_than_an_error(_app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "mempool.space/api/tx/*",
            client::response().status(404).body("Transaction not found"),
        )
        .with("mempool.space/api/blocks/tip/height", "978525");

    assert!(lookup(Chain::Btc, &"0".repeat(64)).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn it_looks_up_an_ethereum_transaction(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "publicnode.com/*",
        client::sequence()
            .push(json!({ "result": eth_tx() }))
            .push(json!({ "result": eth_receipt() }))
            .push(json!({ "result": "0x1950bcc" })),
    );

    let hash = eth_tx()["hash"].as_str().unwrap().to_string();
    let info = lookup(Chain::Eth, &hash).await?.expect("found");

    assert_eq!(info.chain, Chain::Eth);
    assert!(info.confirmations >= 1);

    Ok(())
}

#[laravel::test]
async fn an_unknown_ethereum_hash_is_not_found(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("publicnode.com/*", json!({ "result": null }));

    assert!(lookup(Chain::Eth, &format!("0x{}", "0".repeat(64))).await?.is_none());

    Ok(())
}
