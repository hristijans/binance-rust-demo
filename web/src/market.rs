use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use serde::{Deserialize, Serialize};

/// One entry of Binance's `!miniTicker@arr` stream. Prices arrive as decimal strings.
#[derive(Debug, Clone, Deserialize)]
pub struct MiniTicker {
    #[serde(rename = "s")]
    pub symbol: String,
    #[serde(rename = "c")]
    pub last: String,
    #[serde(rename = "o")]
    pub open: String,
    #[serde(rename = "h")]
    pub high: String,
    #[serde(rename = "l")]
    pub low: String,
    #[serde(rename = "q")]
    pub quote_volume: String,
}

/// What the browser receives for a market.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ticker {
    pub symbol: String,
    pub last: f64,
    pub high: f64,
    pub low: f64,
    pub quote_volume: f64,
    /// 24h change in percent.
    pub change: f64,
}

impl Ticker {
    fn from_mini(mini: &MiniTicker) -> Option<Self> {
        let last: f64 = mini.last.parse().ok()?;
        let open: f64 = mini.open.parse().ok()?;

        if open <= 0.0 {
            return None;
        }

        Some(Self {
            symbol: mini.symbol.clone(),
            last,
            high: mini.high.parse().ok()?,
            low: mini.low.parse().ok()?,
            quote_volume: mini.quote_volume.parse().ok()?,
            change: (last - open) / open * 100.0,
        })
    }
}

/// The `limit` most traded markets quoted in `quote`, busiest first.
pub fn top_by_volume<'a>(minis: impl IntoIterator<Item = &'a MiniTicker>, quote: &str, limit: usize) -> Vec<Ticker> {
    let mut tickers: Vec<Ticker> = minis
        .into_iter()
        .filter(|mini| mini.symbol.ends_with(quote))
        .filter_map(Ticker::from_mini)
        .collect();

    tickers.sort_by(|a, b| b.quote_volume.total_cmp(&a.quote_volume));
    tickers.truncate(limit);
    tickers
}

/// Candle sizes the chart offers.
pub const INTERVALS: [&str; 6] = ["1m", "5m", "15m", "1h", "4h", "1d"];

/// One chart candle, shaped for the browser (`time` is unix seconds).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Candle {
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub closed: bool,
}

impl Candle {
    /// Parses a row of the REST `/klines` response: `[openTime, open, high, low, close, volume, ..]`.
    pub fn from_rest_row(row: &[serde_json::Value]) -> Option<Self> {
        let number = |index: usize| row.get(index)?.as_str()?.parse::<f64>().ok();

        Some(Self {
            time: row.first()?.as_i64()? / 1000,
            open: number(1)?,
            high: number(2)?,
            low: number(3)?,
            close: number(4)?,
            volume: number(5)?,
            closed: true,
        })
    }
}

/// A `<symbol>@kline_<interval>` event from the websocket stream.
#[derive(Debug, Deserialize)]
pub struct KlineEvent {
    #[serde(rename = "s")]
    pub symbol: String,
    #[serde(rename = "k")]
    pub kline: Kline,
}

#[derive(Debug, Deserialize)]
pub struct Kline {
    #[serde(rename = "t")]
    open_time: i64,
    #[serde(rename = "i")]
    pub interval: String,
    #[serde(rename = "o")]
    open: String,
    #[serde(rename = "h")]
    high: String,
    #[serde(rename = "l")]
    low: String,
    #[serde(rename = "c")]
    close: String,
    #[serde(rename = "v")]
    volume: String,
    #[serde(rename = "x")]
    closed: bool,
}

impl KlineEvent {
    pub fn candle(&self) -> Option<Candle> {
        let k = &self.kline;

        Some(Candle {
            time: k.open_time / 1000,
            open: k.open.parse().ok()?,
            high: k.high.parse().ok()?,
            low: k.low.parse().ok()?,
            close: k.close.parse().ok()?,
            volume: k.volume.parse().ok()?,
            closed: k.closed,
        })
    }
}

/// Whether `symbol` looks like a Binance market name, so it is safe to use in a channel or URL.
pub fn is_symbol(symbol: &str) -> bool {
    (5..=20).contains(&symbol.len()) && symbol.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

const QUOTES: [&str; 31] = [
    "USDT", "USDC", "FDUSD", "BUSD", "TUSD", "USDP", "DAI", "BTC", "ETH", "BNB", "XRP", "DOGE", "TRX", "EUR", "TRY",
    "GBP", "BRL", "JPY", "AUD", "PLN", "RON", "ARS", "MXN", "COP", "CZK", "UAH", "ZAR", "IDR", "RUB", "NGN", "AEUR",
];

/// Splits a market name such as `ETHBTC` into base and quote assets.
pub fn split_symbol(symbol: &str) -> Option<(&str, &str)> {
    let quote = QUOTES
        .iter()
        .filter(|quote| symbol.len() > quote.len() && symbol.ends_with(**quote))
        .max_by_key(|quote| quote.len())?;

    Some(symbol.split_at(symbol.len() - quote.len()))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Conversion {
    pub from: String,
    pub to: String,
    pub amount: f64,
    /// How much of `to` one unit of `from` buys.
    pub rate: f64,
    pub result: f64,
    /// The assets traded through, e.g. `["DOGE", "USDT", "EUR"]`.
    pub path: Vec<String>,
}

/// Prices `amount` of `from` in `to`, hopping through other assets (up to three trades) when no direct market exists.
pub fn convert(prices: &HashMap<String, f64>, from: &str, to: &str, amount: f64) -> Option<Conversion> {
    let mut edges: HashMap<&str, Vec<(&str, f64)>> = HashMap::new();

    for (symbol, &price) in prices {
        if price <= 0.0 {
            continue;
        }
        let Some((base, quote)) = split_symbol(symbol) else {
            continue;
        };
        edges.entry(base).or_default().push((quote, price));
        edges.entry(quote).or_default().push((base, 1.0 / price));
    }

    // Prefer routing through USDT, then alphabetical, so equal-length routes are stable.
    for neighbours in edges.values_mut() {
        neighbours.sort_by(|a, b| (a.0 != "USDT", a.0).cmp(&(b.0 != "USDT", b.0)));
    }

    let mut queue = VecDeque::from([(from, 1.0, vec![from])]);
    let mut seen = HashSet::from([from]);

    while let Some((asset, rate, path)) = queue.pop_front() {
        if asset == to {
            return Some(Conversion {
                from: from.into(),
                to: to.into(),
                amount,
                rate,
                result: amount * rate,
                path: path.into_iter().map(String::from).collect(),
            });
        }

        if path.len() > 3 {
            continue;
        }

        for &(next, price) in edges.get(asset).into_iter().flatten() {
            if seen.insert(next) {
                let mut next_path = path.clone();
                next_path.push(next);
                queue.push_back((next, rate * price, next_path));
            }
        }
    }

    None
}

/// Every asset that takes part in at least one market, sorted.
pub fn assets(prices: &HashMap<String, f64>) -> Vec<String> {
    let set: BTreeSet<&str> = prices
        .keys()
        .filter_map(|symbol| split_symbol(symbol))
        .flat_map(|(base, quote)| [base, quote])
        .collect();

    set.into_iter().map(String::from).collect()
}

/// A `<symbol>@depth20` snapshot. Binance omits the symbol, so take it from the stream name.
#[derive(Debug, Deserialize)]
pub struct DepthSnapshot {
    bids: Vec<[String; 2]>,
    asks: Vec<[String; 2]>,
}

/// The order book as the browser draws it: `[price, quantity]` pairs, best price first.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Book {
    pub bids: Vec<[f64; 2]>,
    pub asks: Vec<[f64; 2]>,
}

impl DepthSnapshot {
    pub fn book(&self, levels: usize) -> Book {
        let side = |rows: &[[String; 2]]| {
            rows.iter()
                .take(levels)
                .filter_map(|[price, quantity]| Some([price.parse().ok()?, quantity.parse().ok()?]))
                .collect()
        };

        Book {
            bids: side(&self.bids),
            asks: side(&self.asks),
        }
    }
}

/// A `<symbol>@trade` event.
#[derive(Debug, Deserialize)]
pub struct TradeEvent {
    #[serde(rename = "p")]
    price: String,
    #[serde(rename = "q")]
    quantity: String,
    #[serde(rename = "T")]
    time: i64,
    /// True when the buyer was resting in the book, which makes the aggressor a seller.
    #[serde(rename = "m")]
    buyer_is_maker: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Trade {
    pub price: f64,
    pub quantity: f64,
    /// Milliseconds since the epoch.
    pub time: i64,
    pub buy: bool,
}

impl TradeEvent {
    pub fn trade(&self) -> Option<Trade> {
        Some(Trade {
            price: self.price.parse().ok()?,
            quantity: self.quantity.parse().ok()?,
            time: self.time,
            buy: !self.buyer_is_maker,
        })
    }
}

/// `btcusdt@trade` -> `BTCUSDT`.
pub fn symbol_of_stream(stream: &str) -> Option<String> {
    let symbol = stream.split('@').next().filter(|symbol| !symbol.is_empty())?;
    Some(symbol.to_uppercase())
}
