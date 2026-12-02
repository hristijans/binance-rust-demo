//! Looks up Bitcoin transactions (mempool.space) and Ethereum transactions (a public JSON-RPC node).
//! Neither needs an API key.
use std::collections::BTreeSet;

use laravel::http::client;
use laravel::prelude::*;
use laravel::task;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const BTC_API: &str = "https://mempool.space/api";
const ETH_RPC: &str = "https://ethereum-rpc.publicnode.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Chain {
    Btc,
    Eth,
}

impl Chain {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "btc" => Some(Self::Btc),
            "eth" => Some(Self::Eth),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Btc => "btc",
            Self::Eth => "eth",
        }
    }

    /// Guesses the chain from the shape of a transaction hash: `0x` + 64 hex is Ethereum, bare 64 hex is Bitcoin.
    pub fn detect(hash: &str) -> Option<Self> {
        [Self::Btc, Self::Eth].into_iter().find(|chain| chain.is_hash(hash))
    }

    pub fn is_hash(self, hash: &str) -> bool {
        let (prefix, digits) = match self {
            Self::Btc => ("", hash),
            Self::Eth => ("0x", hash.strip_prefix("0x").unwrap_or("")),
        };

        hash.starts_with(prefix) && digits.len() == 64 && digits.bytes().all(|b| b.is_ascii_hexdigit())
    }

    /// Confirmations after which a transaction is considered settled.
    pub fn final_confirmations(self) -> u64 {
        match self {
            Self::Btc => 3,
            Self::Eth => 12,
        }
    }

    pub fn explorer_url(self, hash: &str) -> String {
        match self {
            Self::Btc => format!("https://mempool.space/tx/{hash}"),
            Self::Eth => format!("https://etherscan.io/tx/{hash}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TxStatus {
    /// Seen by the network, not in a block yet.
    Pending,
    /// In a block, but with fewer confirmations than the chain's settled threshold.
    Confirming,
    Final,
    /// Mined but reverted (Ethereum only).
    Failed,
}

impl TxStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Confirming => "confirming",
            Self::Final => "final",
            Self::Failed => "failed",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        [Self::Pending, Self::Confirming, Self::Final, Self::Failed]
            .into_iter()
            .find(|status| status.as_str() == name)
    }

    /// Nothing more will change, so tracking can stop.
    pub fn is_done(self) -> bool {
        matches!(self, Self::Final | Self::Failed)
    }

    fn from_confirmations(chain: Chain, confirmations: u64) -> Self {
        match confirmations {
            0 => Self::Pending,
            n if n >= chain.final_confirmations() => Self::Final,
            _ => Self::Confirming,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Output {
    pub address: Option<String>,
    pub amount: f64,
}

/// A transaction, in the native unit of its chain (BTC or ETH).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TxInfo {
    pub chain: Chain,
    pub hash: String,
    pub status: TxStatus,
    pub confirmations: u64,
    pub block_height: Option<u64>,
    /// Unix seconds.
    pub block_time: Option<i64>,
    pub fee: Option<f64>,
    /// Total moved to the recipients.
    pub amount: f64,
    pub from: Vec<String>,
    pub to: Vec<Output>,
    pub explorer_url: String,
}

const MAX_ADDRESSES: usize = 5;

impl TxInfo {
    /// Builds a transaction from mempool.space's `/tx/{id}` response and the chain tip height.
    pub fn from_btc(tx: &Value, tip: u64) -> Option<Self> {
        let hash = tx["txid"].as_str()?.to_string();
        let height = tx["status"]["block_height"]
            .as_u64()
            .filter(|_| tx["status"]["confirmed"].as_bool() == Some(true));
        let confirmations = height.map_or(0, |height| (tip + 1).saturating_sub(height));

        let from: BTreeSet<&str> = tx["vin"]
            .as_array()?
            .iter()
            .filter_map(|input| input["prevout"]["scriptpubkey_address"].as_str())
            .collect();

        let outputs: Vec<Output> = tx["vout"]
            .as_array()?
            .iter()
            .map(|output| Output {
                address: output["scriptpubkey_address"].as_str().map(String::from),
                amount: output["value"].as_u64().unwrap_or(0) as f64 / 1e8,
            })
            .collect();

        Some(Self {
            chain: Chain::Btc,
            explorer_url: Chain::Btc.explorer_url(&hash),
            hash,
            status: TxStatus::from_confirmations(Chain::Btc, confirmations),
            confirmations,
            block_height: height,
            block_time: tx["status"]["block_time"].as_i64(),
            fee: tx["fee"].as_u64().map(|sats| sats as f64 / 1e8),
            amount: outputs.iter().map(|output| output.amount).sum(),
            from: from.into_iter().take(MAX_ADDRESSES).map(String::from).collect(),
            to: outputs.into_iter().take(MAX_ADDRESSES).collect(),
        })
    }

    /// Builds a transaction from `eth_getTransactionByHash`, its receipt (absent until mined), and the latest block.
    pub fn from_eth(tx: &Value, receipt: &Value, latest: u64) -> Option<Self> {
        let hash = tx["hash"].as_str()?.to_string();
        let height = tx["blockNumber"].as_str().and_then(hex_u64);
        let confirmations = height.map_or(0, |height| (latest + 1).saturating_sub(height));

        let status = if receipt["status"].as_str() == Some("0x0") {
            TxStatus::Failed
        } else {
            TxStatus::from_confirmations(Chain::Eth, confirmations)
        };

        // Wei values overflow u64 above ~18 ETH.
        let wei = |value: &Value| value.as_str().and_then(hex_u128);
        let eth = |wei: u128| wei as f64 / 1e18;

        let fee = wei(&receipt["gasUsed"])
            .zip(wei(&receipt["effectiveGasPrice"]))
            .map(|(gas, price)| eth(gas * price));

        Some(Self {
            chain: Chain::Eth,
            explorer_url: Chain::Eth.explorer_url(&hash),
            hash,
            status,
            confirmations,
            block_height: height,
            block_time: tx["blockTimestamp"]
                .as_str()
                .and_then(hex_u64)
                .map(|seconds| seconds as i64),
            fee,
            amount: eth(wei(&tx["value"]).unwrap_or(0)),
            from: tx["from"].as_str().map(String::from).into_iter().collect(),
            to: vec![Output {
                address: tx["to"].as_str().map(String::from),
                amount: eth(wei(&tx["value"]).unwrap_or(0)),
            }],
        })
    }
}

fn hex_u64(value: &str) -> Option<u64> {
    u64::from_str_radix(value.trim_start_matches("0x"), 16).ok()
}

fn hex_u128(value: &str) -> Option<u128> {
    u128::from_str_radix(value.trim_start_matches("0x"), 16).ok()
}

/// Looks the transaction up on its chain. `None` means the network doesn't know the hash.
pub async fn lookup(chain: Chain, hash: &str) -> laravel::Result<Option<TxInfo>> {
    match chain {
        Chain::Btc => lookup_btc(hash).await,
        Chain::Eth => lookup_eth(hash).await,
    }
}

async fn lookup_btc(hash: &str) -> laravel::Result<Option<TxInfo>> {
    let (tx, tip) = task::try_join!(
        client::get(format!("{BTC_API}/tx/{hash}")).timeout(10.seconds()),
        client::get(format!("{BTC_API}/blocks/tip/height")).timeout(10.seconds()),
    )?;

    // mempool.space answers an unknown transaction with a 404 and a plain-text body.
    if tx.status() == 404 || tx.status() == 400 {
        return Ok(None);
    }

    let tip = tip.text().trim().parse::<u64>().ok().filter(|_| tip.successful());
    let tx = tx.successful().then(|| tx.json::<Value>().ok()).flatten();

    match (tx, tip) {
        (Some(tx), Some(tip)) => Ok(TxInfo::from_btc(&tx, tip)),
        _ => Err(laravel::abort_with(
            502,
            "The Bitcoin explorer did not give a usable answer.",
        )),
    }
}

async fn lookup_eth(hash: &str) -> laravel::Result<Option<TxInfo>> {
    let (tx, receipt, latest) = task::try_join!(
        rpc("eth_getTransactionByHash", json!([hash])),
        rpc("eth_getTransactionReceipt", json!([hash])),
        rpc("eth_blockNumber", json!([])),
    )?;

    // A hash the node doesn't know (never sent, dropped or replaced) comes back as null.
    if tx.is_null() {
        return Ok(None);
    }

    let latest = latest
        .as_str()
        .and_then(hex_u64)
        .ok_or_else(|| laravel::abort_with(502, "The Ethereum node did not return a block number."))?;

    Ok(TxInfo::from_eth(&tx, &receipt, latest))
}

async fn rpc(method: &str, params: Value) -> laravel::Result<Value> {
    let response: Value = client::post(ETH_RPC)
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
        .timeout(10.seconds())
        .ensure_successful()
        .await?
        .json()?;

    Ok(response["result"].clone())
}
