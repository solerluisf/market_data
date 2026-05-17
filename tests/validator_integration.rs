use ::market_data_service::application::Validator;
use ::market_data_service::domain::*;

fn make_tick(symbol: &str, bid: f64, ask: f64, ts_ns: u64) -> FeedEvent {
    FeedEvent::Tick(NormalizedTick {
        symbol: symbol.to_string(),
        bid_price: bid,
        ask_price: ask,
        bid_size: None,
        ask_size: None,
        bid_exchange: None,
        ask_exchange: None,
        conditions: vec![],
        tape: None,
        timestamp_ns: ts_ns,
        received_ns: ts_ns,
    })
}

fn make_trade(symbol: &str, price: f64, size: f64, ts_ns: u64) -> FeedEvent {
    FeedEvent::Trade(NormalizedTrade {
        symbol: symbol.to_string(),
        price,
        size,
        exchange: None,
        conditions: vec![],
        tape: None,
        trade_id: None,
        timestamp_ns: ts_ns,
        received_ns: ts_ns,
    })
}

fn make_bar(symbol: &str, o: f64, h: f64, l: f64, c: f64, v: f64, ts_ns: u64) -> FeedEvent {
    FeedEvent::Bar(Bar {
        symbol: symbol.to_string(),
        open: o, high: h, low: l, close: c, volume: v,
        vwap: None, trade_count: None,
        timestamp_ns: ts_ns, received_ns: ts_ns,
    })
}

fn now() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64
}

#[test]
fn negative_bid_rejected() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_tick("AAPL", -1.0, 150.0, n), n).is_err());
}

#[test]
fn negative_ask_rejected() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_tick("AAPL", 150.0, -1.0, n), n).is_err());
}

#[test]
fn crossed_market_rejected() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_tick("AAPL", 150.0, 149.0, n), n).is_err());
}

#[test]
fn future_timestamp_rejected() {
    let v = Validator::default();
    let n = now();
    let future = n + 10_000_000_000u64;
    assert!(v.validate(&make_tick("AAPL", 150.0, 150.01, future), n).is_err());
}

#[test]
fn stale_timestamp_rejected() {
    let v = Validator::default();
    let n = now();
    let stale = n - 120_000_000_000u64;
    assert!(v.validate(&make_tick("AAPL", 150.0, 150.01, stale), n).is_err());
}

#[test]
fn empty_symbol_rejected() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_tick("", 150.0, 150.01, n), n).is_err());
}

#[test]
fn negative_trade_price_rejected() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_trade("AAPL", -1.0, 100.0, n), n).is_err());
}

#[test]
fn zero_trade_size_rejected() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_trade("AAPL", 150.0, 0.0, n), n).is_err());
}

#[test]
fn bar_high_less_than_low_rejected() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_bar("AAPL", 150.0, 140.0, 155.0, 152.0, 1000.0, n), n).is_err());
}

#[test]
fn bar_negative_open_rejected() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_bar("AAPL", -1.0, 155.0, 145.0, 152.0, 1000.0, n), n).is_err());
}

#[test]
fn valid_tick_accepted() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_tick("AAPL", 150.0, 150.01, n), n).is_ok());
}

#[test]
fn valid_trade_accepted() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_trade("AAPL", 150.0, 100.0, n), n).is_ok());
}

#[test]
fn valid_bar_accepted() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&make_bar("AAPL", 150.0, 155.0, 145.0, 152.0, 1000.0, n), n).is_ok());
}

#[test]
fn alert_events_always_accepted() {
    let v = Validator::default();
    let n = now();
    assert!(v.validate(&FeedEvent::Alert(FeedAlert::LatencySpike {
        symbol: "AAPL".to_string(),
        latency_ms: 200.0,
        threshold_ms: 100.0,
    }), n).is_ok());
}
