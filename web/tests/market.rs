use app::market::{MiniTicker, top_by_volume};

fn mini(symbol: &str, last: &str, open: &str, quote_volume: &str) -> MiniTicker {
    MiniTicker {
        symbol: symbol.into(),
        last: last.into(),
        open: open.into(),
        high: last.into(),
        low: open.into(),
        quote_volume: quote_volume.into(),
    }
}

#[test]
fn it_keeps_the_busiest_markets_for_the_quote_asset() {
    let minis = [
        mini("ETHUSDT", "110", "100", "500"),
        mini("BTCUSDT", "50", "100", "900"),
        mini("ETHBTC", "0.05", "0.05", "9999"),
        mini("XRPUSDT", "1", "1", "100"),
    ];

    let top = top_by_volume(&minis, "USDT", 2);

    let symbols: Vec<_> = top.iter().map(|t| t.symbol.as_str()).collect();
    assert_eq!(symbols, ["BTCUSDT", "ETHUSDT"]);
    assert_eq!(top[0].change, -50.0);
    assert!((top[1].change - 10.0).abs() < 1e-9);
}

#[test]
fn it_skips_markets_with_unusable_prices() {
    let minis = [mini("DEADUSDT", "1", "0", "10"), mini("BADUSDT", "x", "1", "10")];

    assert!(top_by_volume(&minis, "USDT", 10).is_empty());
}

mod conversion {
    use std::collections::HashMap;

    use app::market::{assets, convert, is_symbol, split_symbol};

    fn prices() -> HashMap<String, f64> {
        [
            ("BTCUSDT", 60000.0),
            ("ETHBTC", 0.05),
            ("EURUSDT", 1.2),
            ("DOGEUSDT", 0.3),
            ("USDCUSDT", 1.0),
        ]
        .into_iter()
        .map(|(symbol, price)| (symbol.to_string(), price))
        .collect()
    }

    #[test]
    fn it_splits_markets_into_base_and_quote() {
        assert_eq!(split_symbol("BTCUSDT"), Some(("BTC", "USDT")));
        assert_eq!(split_symbol("ETHBTC"), Some(("ETH", "BTC")));
        assert_eq!(split_symbol("USDCUSDT"), Some(("USDC", "USDT")));
        assert_eq!(split_symbol("USDT"), None);
    }

    #[test]
    fn it_validates_symbol_names() {
        assert!(is_symbol("BTCUSDT"));
        assert!(!is_symbol("btcusdt"));
        assert!(!is_symbol("BTC/USDT"));
        assert!(!is_symbol("BTC"));
    }

    #[test]
    fn it_converts_across_a_direct_market_in_both_directions() {
        let forward = convert(&prices(), "BTC", "USDT", 2.0).unwrap();
        assert_eq!(forward.result, 120000.0);
        assert_eq!(forward.path, ["BTC", "USDT"]);

        let backward = convert(&prices(), "USDT", "BTC", 6000.0).unwrap();
        assert!((backward.result - 0.1).abs() < 1e-12);
    }

    #[test]
    fn it_routes_through_other_assets_when_there_is_no_direct_market() {
        let conversion = convert(&prices(), "DOGE", "EUR", 1200.0).unwrap();

        assert_eq!(conversion.path, ["DOGE", "USDT", "EUR"]);
        assert!((conversion.result - 300.0).abs() < 1e-9);
    }

    #[test]
    fn it_converts_an_asset_to_itself_and_rejects_unknown_ones() {
        assert_eq!(convert(&prices(), "BTC", "BTC", 3.0).unwrap().result, 3.0);
        assert!(convert(&prices(), "BTC", "NOPE", 1.0).is_none());
    }

    #[test]
    fn it_lists_every_traded_asset_once() {
        assert_eq!(assets(&prices()), ["BTC", "DOGE", "ETH", "EUR", "USDC", "USDT"]);
    }
}

mod candles {
    use app::market::{Candle, KlineEvent};
    use serde_json::json;

    #[test]
    fn it_parses_a_rest_kline_row() {
        let row = json!([
            1796243100000_i64,
            "1",
            "3",
            "0.5",
            "2",
            "10.5",
            1796243159999_i64,
            "0",
            0,
            "0",
            "0",
            "0"
        ]);

        let candle = Candle::from_rest_row(row.as_array().unwrap()).unwrap();

        assert_eq!(
            candle,
            Candle {
                time: 1796243100,
                open: 1.0,
                high: 3.0,
                low: 0.5,
                close: 2.0,
                volume: 10.5,
                closed: true
            }
        );
    }

    #[test]
    fn it_parses_a_streamed_kline_event() {
        let event: KlineEvent = serde_json::from_value(json!({
            "e": "kline", "E": 1, "s": "BTCUSDT",
            "k": { "t": 1796243100000_i64, "T": 1, "s": "BTCUSDT", "i": "1m", "o": "1", "c": "2", "h": "3", "l": "0.5", "v": "9", "x": false }
        }))
        .unwrap();

        assert_eq!(event.symbol, "BTCUSDT");
        assert_eq!(event.kline.interval, "1m");
        let candle = event.candle().unwrap();
        assert_eq!((candle.time, candle.close, candle.closed), (1796243100, 2.0, false));
    }
}

mod order_book {
    use app::market::{DepthSnapshot, TradeEvent, symbol_of_stream};
    use serde_json::json;

    #[test]
    fn it_trims_the_book_to_the_requested_depth() {
        let snapshot: DepthSnapshot = serde_json::from_value(json!({
            "lastUpdateId": 1,
            "bids": [["10.5", "1"], ["10.4", "2"], ["10.3", "3"]],
            "asks": [["10.6", "4"], ["bad", "1"]]
        }))
        .unwrap();

        let book = snapshot.book(2);

        assert_eq!(book.bids, [[10.5, 1.0], [10.4, 2.0]]);
        assert_eq!(book.asks, [[10.6, 4.0]]);
    }

    #[test]
    fn it_reads_the_aggressor_side_of_a_trade() {
        let sell: TradeEvent =
            serde_json::from_value(json!({ "e": "trade", "s": "BTCUSDT", "p": "100", "q": "0.5", "T": 5, "m": true }))
                .unwrap();
        let buy: TradeEvent =
            serde_json::from_value(json!({ "e": "trade", "s": "BTCUSDT", "p": "100", "q": "0.5", "T": 5, "m": false }))
                .unwrap();

        assert!(!sell.trade().unwrap().buy);
        assert!(buy.trade().unwrap().buy);
    }

    #[test]
    fn it_takes_the_symbol_from_the_stream_name() {
        assert_eq!(symbol_of_stream("btcusdt@depth20@100ms").as_deref(), Some("BTCUSDT"));
        assert_eq!(symbol_of_stream("@trade"), None);
    }
}
