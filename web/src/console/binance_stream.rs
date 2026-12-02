use std::collections::{HashMap, HashSet};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use laravel::broadcast;
use laravel::console::{Console, command};
use laravel::model::update;
use laravel::task;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::{MissedTickBehavior, interval};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

use crate::market::{self, Book, DepthSnapshot, KlineEvent, MiniTicker, Trade, TradeEvent, symbol_of_stream};
use crate::models::{ChartSubscription, PriceAlert};
use crate::stats::{self, RELAY, Reporter};

const STREAM_URL: &str = "wss://stream.binance.com:9443/stream?streams=!miniTicker@arr";
const TICKERS: &str = "!miniTicker@arr";

/// Binance allows 1,024 streams per connection; charts are far fewer than that.
const MAX_CHARTS: u64 = 40;

/// Order book rows sent to the browser, per side.
const BOOK_LEVELS: usize = 12;
/// Trades kept per symbol between two flushes, so a burst can't outgrow Reverb's request limit.
const MAX_TRADES_PER_FLUSH: usize = 30;

/// What arrived from Binance since the last flush, per symbol.
#[derive(Default)]
struct Books {
    depth: HashMap<String, Book>,
    trades: HashMap<String, Vec<Trade>>,
}

#[derive(Deserialize)]
struct Frame {
    stream: Option<String>,
    data: Option<Value>,
}

/// Relay Binance's live market stream to browsers until stopped.
#[command("binance:stream", long_running)]
pub async fn stream(
    /// Quote asset to list markets for.
    #[arg(long, default_value = "USDT")]
    quote: String,
    /// How many of the busiest markets to broadcast.
    #[arg(long, default_value_t = 100)]
    limit: usize,
    console: &mut Console,
) -> laravel::Result<u8> {
    let shutdown = console.trap_shutdown()?;
    let mut backoff = 1;
    let mut reporter = Reporter::new("stream", 5);

    loop {
        console.info(format!("Connecting to {STREAM_URL}"));

        let outcome = task::select! {
            outcome = relay(&quote, limit, &mut backoff, &mut reporter) => outcome,
            _ = shutdown.wait() => {
                console.info("Shutting down.");
                return Ok(0);
            }
        };

        stats::set(&RELAY.connected, 0);
        stats::add(&RELAY.reconnects, 1);
        tracing::warn!(%outcome, "binance stream dropped; reconnecting in {backoff}s");
        console.warn(format!("Stream dropped ({outcome}). Reconnecting in {backoff}s."));

        task::select! {
            _ = task::sleep(Duration::from_secs(backoff)) => {}
            _ = shutdown.wait() => return Ok(0),
        }

        backoff = (backoff * 2).min(30);
    }
}

/// Runs one websocket session until it fails, returning why.
async fn relay(quote: &str, limit: usize, backoff: &mut u64, reporter: &mut Reporter) -> String {
    let (socket, _) = match connect_async(STREAM_URL).await {
        Ok(connection) => connection,
        Err(error) => return format!("connect failed: {error}"),
    };
    let (mut sink, mut incoming) = socket.split();
    stats::set(&RELAY.connected, 1);
    stats::set(&RELAY.connected_at_ms, stats::now_ms());

    // The ticker stream only lists markets that traded in the last second, so keep the latest of each.
    let mut latest: HashMap<String, MiniTicker> = HashMap::new();
    // Kline streams we have asked Binance for on this connection.
    let mut followed: HashSet<String> = HashSet::new();
    let mut request_id = 0;
    let mut books = Books::default();
    // Alerts nobody has been told about yet, reloaded every couple of seconds.
    let mut alerts: Vec<PriceAlert> = Vec::new();

    let mut sync = interval(Duration::from_secs(2));
    sync.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut flush = interval(Duration::from_millis(500));
    flush.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut report = interval(Duration::from_secs(5));
    report.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        task::select! {
            _ = sync.tick() => {
                if let Err(error) = follow_open_charts(&mut sink, &mut followed, &mut request_id).await {
                    return format!("subscribe failed: {error}");
                }
                reload_alerts(&mut alerts).await;
                stats::set(&RELAY.followed_streams, followed.len() as u64);
                stats::set(&RELAY.pending_alerts, alerts.len() as u64);
            }
            _ = report.tick() => {
                let (counters, gauges) = stats::relay_snapshot();
                if let Err(error) = reporter.report(&counters, gauges).await {
                    tracing::warn!(%error, "could not record stream stats");
                }
            }
            _ = flush.tick() => {
                flush_books(&mut books).await;
                fire_alerts(&mut alerts, &latest).await;
            }
            message = incoming.next() => {
                let message = match message {
                    Some(Ok(message)) => message,
                    Some(Err(error)) => return format!("read failed: {error}"),
                    None => return "closed by server".into(),
                };

                if let Message::Text(text) = message {
                    *backoff = 1;
                    stats::add(&RELAY.messages, 1);
                    stats::add(&RELAY.bytes, text.len() as u64);
                    stats::set(&RELAY.last_message_ms, stats::now_ms());
                    publish(&text, &mut latest, &mut books, quote, limit).await;
                }
            }
        }
    }
}

/// Subscribes to the kline streams of charts people have open, and drops the ones nobody watches.
async fn follow_open_charts<S>(
    sink: &mut S,
    followed: &mut HashSet<String>,
    request_id: &mut u64,
) -> Result<(), S::Error>
where
    S: futures_util::Sink<Message> + Unpin,
{
    let wanted = match open_charts().await {
        Ok(wanted) => wanted,
        Err(error) => {
            tracing::warn!(%error, "could not read chart subscriptions");
            return Ok(());
        }
    };

    for (method, streams) in [
        ("SUBSCRIBE", wanted.difference(followed).cloned().collect::<Vec<_>>()),
        ("UNSUBSCRIBE", followed.difference(&wanted).cloned().collect::<Vec<_>>()),
    ] {
        if streams.is_empty() {
            continue;
        }

        *request_id += 1;
        let request = json!({ "method": method, "params": streams, "id": request_id });
        sink.send(Message::Text(request.to_string().into())).await?;

        match method {
            "SUBSCRIBE" => followed.extend(streams),
            _ => streams.iter().for_each(|stream| {
                followed.remove(stream);
            }),
        }
    }

    Ok(())
}

async fn open_charts() -> laravel::Result<HashSet<String>> {
    ChartSubscription::query()
        .filter(ChartSubscription::expires_at.lt(laravel::now()))
        .delete()
        .await?;

    let charts = ChartSubscription::query()
        .filter(ChartSubscription::expires_at.gt(laravel::now()))
        .limit(MAX_CHARTS)
        .get()
        .await?;

    let mut streams = HashSet::new();

    for chart in charts {
        let symbol = chart.symbol.to_lowercase();

        streams.insert(format!("{symbol}@kline_{}", chart.interval));
        streams.insert(format!("{symbol}@depth20@100ms"));
        streams.insert(format!("{symbol}@trade"));
    }

    Ok(streams)
}

/// Forwards one frame from Binance to the browsers watching it.
async fn publish(text: &str, latest: &mut HashMap<String, MiniTicker>, books: &mut Books, quote: &str, limit: usize) {
    let Ok(Frame {
        stream: Some(stream),
        data: Some(data),
    }) = serde_json::from_str(text)
    else {
        return;
    };

    let sent = std::time::Instant::now();
    let result = if stream == TICKERS {
        let Ok(minis) = serde_json::from_value::<Vec<MiniTicker>>(data) else {
            return;
        };
        latest.extend(minis.into_iter().map(|mini| (mini.symbol.clone(), mini)));

        let tickers = market::top_by_volume(latest.values(), quote, limit);
        broadcast::public("market")
            .send_now("tickers", json!({ "tickers": tickers }))
            .await
    } else if stream.contains("@kline_") {
        let Ok(event) = serde_json::from_value::<KlineEvent>(data) else {
            return;
        };
        let Some(candle) = event.candle() else { return };

        let channel = format!("kline.{}.{}", event.symbol, event.kline.interval);
        broadcast::public(channel).send_now("candle", json!(candle)).await
    } else if stream.ends_with("@depth20@100ms") {
        // Depth arrives 10 times a second; keep only the newest and let the flush publish it.
        if let (Some(symbol), Ok(snapshot)) = (symbol_of_stream(&stream), serde_json::from_value::<DepthSnapshot>(data))
        {
            books.depth.insert(symbol, snapshot.book(BOOK_LEVELS));
        }
        return;
    } else if stream.ends_with("@trade") {
        let Ok(event) = serde_json::from_value::<TradeEvent>(data) else {
            return;
        };
        if let (Some(symbol), Some(trade)) = (symbol_of_stream(&stream), event.trade()) {
            let trades = books.trades.entry(symbol).or_default();
            if trades.len() < MAX_TRADES_PER_FLUSH {
                trades.push(trade);
            }
        }
        return;
    } else {
        return;
    };

    stats::add(&RELAY.broadcasts, 1);
    stats::add(&RELAY.broadcast_micros, sent.elapsed().as_micros() as u64);

    if let Err(error) = result {
        stats::add(&RELAY.broadcast_failures, 1);
        tracing::warn!(%error, %stream, "could not publish to reverb");
    }
}

/// Publishes the newest order book and the trades of each followed symbol.
async fn flush_books(books: &mut Books) {
    for (symbol, book) in books.depth.drain() {
        let sent = std::time::Instant::now();
        let result = broadcast::public(format!("book.{symbol}"))
            .send_now("depth", json!(book))
            .await;
        stats::add(&RELAY.broadcasts, 1);
        stats::add(&RELAY.broadcast_micros, sent.elapsed().as_micros() as u64);
        if let Err(error) = result {
            stats::add(&RELAY.broadcast_failures, 1);
            tracing::warn!(%error, %symbol, "could not publish order book");
        }
    }

    for (symbol, trades) in books.trades.drain() {
        let sent = std::time::Instant::now();
        let result = broadcast::public(format!("book.{symbol}"))
            .send_now("trades", json!({ "trades": trades }))
            .await;
        stats::add(&RELAY.broadcasts, 1);
        stats::add(&RELAY.broadcast_micros, sent.elapsed().as_micros() as u64);
        if let Err(error) = result {
            stats::add(&RELAY.broadcast_failures, 1);
            tracing::warn!(%error, %symbol, "could not publish trades");
        }
    }
}

async fn reload_alerts(alerts: &mut Vec<PriceAlert>) {
    match PriceAlert::query()
        .filter(PriceAlert::triggered_at.is_null())
        .get()
        .await
    {
        Ok(rows) => *alerts = rows,
        Err(error) => tracing::warn!(%error, "could not read price alerts"),
    }
}

/// Tells users whose price target has been reached. Each alert fires once, however many relays run.
async fn fire_alerts(alerts: &mut Vec<PriceAlert>, latest: &HashMap<String, MiniTicker>) {
    let mut reached = Vec::new();

    alerts.retain(|alert| {
        let price = latest.get(&alert.symbol).and_then(|mini| mini.last.parse::<f64>().ok());

        match price {
            Some(price) if alert.is_reached(price) => {
                reached.push((alert.clone(), price));
                false
            }
            _ => true,
        }
    });

    for (alert, price) in reached {
        // Claiming the row first means a restart or a second relay can't send the same alert twice.
        let claimed =
            update!(PriceAlert::query().filter(PriceAlert::id.eq(alert.id) & PriceAlert::triggered_at.is_null()) {
                triggered_at: laravel::now(),
                triggered_price: price,
            })
            .await;

        match claimed {
            Ok(1) => {
                stats::add(&RELAY.alerts_fired, 1);
                let payload = json!({
                    "id": alert.id,
                    "symbol": alert.symbol,
                    "direction": alert.direction,
                    "target_price": alert.target_price,
                    "price": price,
                });

                if let Err(error) = broadcast::private(format!("users.{}", alert.user_id))
                    .send_now("AlertTriggered", payload)
                    .await
                {
                    tracing::warn!(%error, alert = alert.id, "could not publish alert");
                }
            }
            Ok(_) => {}
            Err(error) => tracing::warn!(%error, alert = alert.id, "could not claim alert"),
        }
    }
}
