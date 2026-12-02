//! Runtime numbers for the stats page.
//!
//! Every long-running process (web server, queue worker, stream relay, transaction watcher) measures itself and
//! writes one row to `process_stats` every few seconds. The page reads the rows, so it works the same on one
//! machine or on five containers, and a process that stops reporting shows up as down.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use laravel::db;
use serde_json::{Map, Value, json};

/// Linux reports CPU time in 1/100 s on every platform we deploy to.
const CLOCK_TICKS_PER_SECOND: f64 = 100.0;

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn bump(counter: &AtomicU64, by: u64) {
    counter.fetch_add(by, Relaxed);
}

macro_rules! counters {
    ($(#[$meta:meta])* $name:ident { $($field:ident),* $(,)? }) => {
        $(#[$meta])*
        pub struct $name { $(pub $field: AtomicU64),* }

        impl $name {
            pub const fn new() -> Self {
                Self { $($field: AtomicU64::new(0)),* }
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

counters!(
    /// What the web server has handled.
    Http {
        requests,
        ok,
        redirects,
        client_errors,
        server_errors,
        in_flight,
        micros_total,
        slowest_micros
    }
);
counters!(
    /// What the Binance relay has done.
    Relay {
        connected,
        connected_at_ms,
        reconnects,
        messages,
        bytes,
        broadcasts,
        broadcast_failures,
        broadcast_micros,
        last_message_ms,
        followed_streams,
        pending_alerts,
        alerts_fired,
    }
);
counters!(
    /// What the transaction watcher has done.
    Chain {
        polls,
        lookups,
        lookup_failures,
        updates_sent,
        last_poll_ms,
        unsettled,
        last_poll_at_ms
    }
);

pub static HTTP: Http = Http::new();
pub static RELAY: Relay = Relay::new();
pub static CHAIN: Chain = Chain::new();

pub fn set(counter: &AtomicU64, value: u64) {
    counter.store(value, Relaxed);
}

pub fn add(counter: &AtomicU64, by: u64) {
    bump(counter, by);
}

/// Records one finished HTTP request.
pub fn record_request(status: u16, elapsed: std::time::Duration) {
    let micros = elapsed.as_micros() as u64;
    bump(&HTTP.requests, 1);
    bump(&HTTP.micros_total, micros);
    HTTP.slowest_micros.fetch_max(micros, Relaxed);

    bump(
        match status {
            500.. => &HTTP.server_errors,
            400..=499 => &HTTP.client_errors,
            300..=399 => &HTTP.redirects,
            _ => &HTTP.ok,
        },
        1,
    );
}

/// Measures this process and turns counters into per-second rates between reports.
pub struct Reporter {
    name: &'static str,
    every_secs: u64,
    started: Instant,
    last_at: Instant,
    last_cpu_ticks: Option<f64>,
    last_counters: HashMap<&'static str, u64>,
}

impl Reporter {
    pub fn new(name: &'static str, every_secs: u64) -> Self {
        Self {
            name,
            every_secs,
            started: Instant::now(),
            last_at: Instant::now(),
            last_cpu_ticks: None,
            last_counters: HashMap::new(),
        }
    }

    /// Writes this process's numbers. `counters` are running totals, reported with a per-second rate;
    /// `gauges` are current values reported as they are.
    pub async fn report(&mut self, counters: &[(&'static str, u64)], gauges: Value) -> laravel::Result<()> {
        let elapsed = self.last_at.elapsed().as_secs_f64().max(0.001);
        self.last_at = Instant::now();

        let cpu_ticks = cpu_ticks();
        let cpu_percent = match (self.last_cpu_ticks, cpu_ticks) {
            (Some(before), Some(now)) => ((now - before) / CLOCK_TICKS_PER_SECOND / elapsed * 100.0).max(0.0),
            _ => 0.0,
        };
        self.last_cpu_ticks = cpu_ticks;

        let mut metrics = match gauges {
            Value::Object(map) => map,
            _ => Map::new(),
        };
        metrics.insert("every".into(), json!(self.every_secs));

        for (key, total) in counters {
            let before = self.last_counters.insert(key, *total).unwrap_or(*total);
            metrics.insert((*key).into(), json!(total));
            metrics.insert(
                format!("{key}_per_sec"),
                json!(((total.saturating_sub(before)) as f64 / elapsed * 100.0).round() / 100.0),
            );
        }

        let (memory, threads) = memory_and_threads();
        let pid = std::process::id() as i64;
        let (cpu, memory, threads) = (cpu_percent, memory as i64, threads as i64);
        let uptime = self.started.elapsed().as_secs() as i64;
        let text = Value::Object(metrics).to_string();
        let name = self.name;
        let reported = now_ms() as i64;

        db::query!(
            "INSERT INTO process_stats (name, pid, cpu_percent, memory_bytes, threads, uptime_secs, metrics, reported_ms) \
             VALUES ({name}, {pid}, {cpu}, {memory}, {threads}, {uptime}, {text}, {reported}) \
             ON CONFLICT (name) DO UPDATE SET pid = EXCLUDED.pid, cpu_percent = EXCLUDED.cpu_percent, \
             memory_bytes = EXCLUDED.memory_bytes, threads = EXCLUDED.threads, uptime_secs = EXCLUDED.uptime_secs, \
             metrics = EXCLUDED.metrics, reported_ms = EXCLUDED.reported_ms"
        )
        .update()
        .await?;

        Ok(())
    }
}

/// CPU time this process has used (user + system), in clock ticks.
fn cpu_ticks() -> Option<f64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // The command name is in parentheses and may contain spaces, so count fields after the last one.
    let rest = stat.rsplit_once(')')?.1;
    let mut fields = rest.split_whitespace();
    let user: f64 = fields.nth(11)?.parse().ok()?;
    let system: f64 = fields.next()?.parse().ok()?;
    Some(user + system)
}

/// Resident memory in bytes and the number of threads.
fn memory_and_threads() -> (u64, u64) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |name: &str| -> u64 {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|value| value.trim().trim_end_matches("kB").trim().parse().ok())
            .unwrap_or(0)
    };

    (field("VmRSS:") * 1024, field("Threads:"))
}

/// The machine (or container host) the app is running on.
pub fn host() -> Value {
    let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let load: Vec<f64> = load.split_whitespace().take(3).filter_map(|n| n.parse().ok()).collect();

    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let kb = |name: &str| -> u64 {
        meminfo
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|value| value.trim().trim_end_matches("kB").trim().parse().ok())
            .unwrap_or(0)
    };

    json!({
        "cpus": std::thread::available_parallelism().map_or(1, |n| n.get()),
        "load": load,
        "memory_total": kb("MemTotal:") * 1024,
        "memory_available": kb("MemAvailable:") * 1024,
    })
}

static WEB: OnceLock<Mutex<Reporter>> = OnceLock::new();
static QUEUE: OnceLock<Mutex<Reporter>> = OnceLock::new();

/// Tick: the web server reports itself.
pub async fn report_web() -> laravel::Result<()> {
    let reporter = WEB.get_or_init(|| Mutex::new(Reporter::new("web", 3)));
    let requests = HTTP.requests.load(Relaxed);
    let micros = HTTP.micros_total.load(Relaxed);

    let counters = [
        ("requests", requests),
        ("ok", HTTP.ok.load(Relaxed)),
        ("redirects", HTTP.redirects.load(Relaxed)),
        ("client_errors", HTTP.client_errors.load(Relaxed)),
        ("server_errors", HTTP.server_errors.load(Relaxed)),
    ];
    let gauges = json!({
        "in_flight": HTTP.in_flight.load(Relaxed),
        "avg_ms": if requests == 0 { 0.0 } else { micros as f64 / requests as f64 / 1000.0 },
        "slowest_ms": HTTP.slowest_micros.load(Relaxed) as f64 / 1000.0,
    });

    // The std mutex is never held across an await: take the reporter out, report, put it back.
    let mut taken = std::mem::replace(&mut *reporter.lock().unwrap(), Reporter::new("web", 3));
    let result = taken.report(&counters, gauges).await;
    *reporter.lock().unwrap() = taken;
    result
}

/// Tick: each queue worker reports itself.
pub async fn report_queue() -> laravel::Result<()> {
    let reporter = QUEUE.get_or_init(|| Mutex::new(Reporter::new("queue", 3)));
    let mut taken = std::mem::replace(&mut *reporter.lock().unwrap(), Reporter::new("queue", 3));
    let result = taken.report(&[], json!({})).await;
    *reporter.lock().unwrap() = taken;
    result
}

fn value(counter: &AtomicU64) -> u64 {
    counter.load(Relaxed)
}

/// Counters and gauges the relay reports.
pub fn relay_snapshot() -> ([(&'static str, u64); 5], Value) {
    let broadcasts = value(&RELAY.broadcasts);
    let last = value(&RELAY.last_message_ms);

    (
        [
            ("messages", value(&RELAY.messages)),
            ("bytes", value(&RELAY.bytes)),
            ("broadcasts", broadcasts),
            ("broadcast_failures", value(&RELAY.broadcast_failures)),
            ("alerts_fired", value(&RELAY.alerts_fired)),
        ],
        json!({
            "connected": value(&RELAY.connected) == 1,
            "connection_secs": if value(&RELAY.connected) == 1 { now_ms().saturating_sub(value(&RELAY.connected_at_ms)) / 1000 } else { 0 },
            "reconnects": value(&RELAY.reconnects),
            "last_message_ago_ms": if last == 0 { Value::Null } else { json!(now_ms().saturating_sub(last)) },
            "broadcast_avg_ms": if broadcasts == 0 { 0.0 } else { value(&RELAY.broadcast_micros) as f64 / broadcasts as f64 / 1000.0 },
            "followed_streams": value(&RELAY.followed_streams),
            "pending_alerts": value(&RELAY.pending_alerts),
        }),
    )
}

/// Counters and gauges the transaction watcher reports.
pub fn chain_snapshot() -> ([(&'static str, u64); 4], Value) {
    let last = value(&CHAIN.last_poll_at_ms);

    (
        [
            ("polls", value(&CHAIN.polls)),
            ("lookups", value(&CHAIN.lookups)),
            ("lookup_failures", value(&CHAIN.lookup_failures)),
            ("updates_sent", value(&CHAIN.updates_sent)),
        ],
        json!({
            "unsettled": value(&CHAIN.unsettled),
            "last_poll_ms": value(&CHAIN.last_poll_ms),
            "last_poll_ago_secs": if last == 0 { Value::Null } else { json!(now_ms().saturating_sub(last) / 1000) },
        }),
    )
}

/// Everything the page shows.
pub async fn overview() -> laravel::Result<Value> {
    let now = now_ms();

    let mut processes = Vec::new();
    for row in db::query!(
        "SELECT name, pid, cpu_percent, memory_bytes, threads, uptime_secs, metrics, reported_ms \
         FROM process_stats ORDER BY name"
    )
    .select()
    .await?
    {
        let metrics: Value = serde_json::from_str(&row.try_get::<String>("metrics")?).unwrap_or(Value::Null);
        let reported: i64 = row.try_get("reported_ms")?;
        let age_secs = now.saturating_sub(reported as u64) / 1000;
        let every = metrics["every"].as_u64().unwrap_or(5);

        processes.push(json!({
            "name": row.try_get::<String>("name")?,
            "pid": row.try_get::<i64>("pid")?,
            "cpu_percent": row.try_get::<f64>("cpu_percent")?,
            "memory_bytes": row.try_get::<i64>("memory_bytes")?,
            "threads": row.try_get::<i64>("threads")?,
            "uptime_secs": row.try_get::<i64>("uptime_secs")?,
            "age_secs": age_secs,
            "up": age_secs <= every * 3 + 2,
            "metrics": metrics,
        }));
    }

    Ok(json!({
        "at": now,
        "host": host(),
        "processes": processes,
        "database": database().await,
    }))
}

macro_rules! count {
    ($sql:literal) => {
        db::query!($sql).scalar::<i64>().await.ok().flatten().unwrap_or(0)
    };
}

async fn database() -> Value {
    let started = Instant::now();
    let reachable = db::query!("SELECT 1").scalar::<i64>().await.is_ok();
    let latency_ms = started.elapsed().as_secs_f64() * 1000.0;

    let now = laravel::now();
    let live_charts = db::query!("SELECT COUNT(*) FROM chart_subscriptions WHERE expires_at > {now}")
        .scalar::<i64>()
        .await
        .ok()
        .flatten()
        .unwrap_or(0);

    json!({
        "reachable": reachable,
        "latency_ms": latency_ms,
        "size_bytes": count!("SELECT pg_database_size(current_database())"),
        "connections": count!("SELECT COUNT(*) FROM pg_stat_activity WHERE datname = current_database()"),
        "connections_active": count!("SELECT COUNT(*) FROM pg_stat_activity WHERE datname = current_database() AND state = 'active'"),
        "connections_max": count!("SELECT current_setting('max_connections')::bigint"),
        "users": count!("SELECT COUNT(*) FROM users"),
        "alerts_active": count!("SELECT COUNT(*) FROM price_alerts WHERE triggered_at IS NULL"),
        "alerts_fired": count!("SELECT COUNT(*) FROM price_alerts WHERE triggered_at IS NOT NULL"),
        "tx_tracked": count!("SELECT COUNT(*) FROM tracked_transactions"),
        "tx_settled": count!("SELECT COUNT(*) FROM tracked_transactions WHERE status IN ('final', 'failed')"),
        "open_charts": live_charts,
        "jobs_waiting": count!("SELECT COUNT(*) FROM jobs"),
    })
}
