use ::market_data_service::application::decoder::{decode_event, to_feed_event, parse_timestamp_ns};
use ::market_data_service::domain::*;
use ::market_data_service::ports::RawFeedMessage;
use ::market_data_service::adapters::wire_codec::encode_market_data_event;

fn make_raw(event: MarketDataEvent) -> RawFeedMessage {
    RawFeedMessage {
        topic: format!("market_data.{}", event.symbol),
        payload: encode_market_data_event(&event).unwrap(),
        received_ns: now_ns(),
    }
}

#[test]
fn tick_with_required_fields_decodes() {
    let event = MarketDataEvent {
        symbol: "AAPL".to_string(),
        event_type: MarketDataEventType::Tick,
        timestamp: "2026-05-08T10:00:00Z".to_string(),
        payload: serde_json::json!({
            "bid_price": 150.0,
            "ask_price": 150.01,
        }),
    };

    let decoded = decode_event(&make_raw(event.clone())).unwrap();
    assert_eq!(decoded.symbol, "AAPL");
    assert_eq!(decoded.event_type, MarketDataEventType::Tick);

    let feed = to_feed_event(decoded, now_ns()).unwrap();
    if let FeedEvent::Tick(t) = feed {
        assert_eq!(t.bid_price, 150.0);
        assert_eq!(t.ask_price, 150.01);
    } else {
        panic!("Expected Tick");
    }
}

#[test]
fn book_update_decodes_to_tick() {
    let event = MarketDataEvent {
        symbol: "SPY".to_string(),
        event_type: MarketDataEventType::BookUpdate,
        timestamp: "2026-05-08T10:00:00Z".to_string(),
        payload: serde_json::json!({
            "bid_price": 500.0,
            "ask_price": 500.05,
        }),
    };

    let decoded = decode_event(&make_raw(event)).unwrap();
    let feed = to_feed_event(decoded, now_ns()).unwrap();
    assert!(matches!(feed, FeedEvent::Tick(_)));
}

#[test]
fn trade_decodes() {
    let event = MarketDataEvent {
        symbol: "TSLA".to_string(),
        event_type: MarketDataEventType::Trade,
        timestamp: "2026-05-08T10:00:00Z".to_string(),
        payload: serde_json::json!({
            "price": 250.0,
            "size": 100.0,
        }),
    };

    let decoded = decode_event(&make_raw(event)).unwrap();
    let feed = to_feed_event(decoded, now_ns()).unwrap();
    if let FeedEvent::Trade(t) = feed {
        assert_eq!(t.price, 250.0);
        assert_eq!(t.size, 100.0);
    } else {
        panic!("Expected Trade");
    }
}

#[test]
fn bar_decodes() {
    let event = MarketDataEvent {
        symbol: "AAPL".to_string(),
        event_type: MarketDataEventType::Bar,
        timestamp: "2026-05-08T10:00:00Z".to_string(),
        payload: serde_json::json!({
            "open": 150.0,
            "high": 155.0,
            "low": 149.0,
            "close": 154.0,
            "volume": 1000000.0,
        }),
    };

    let decoded = decode_event(&make_raw(event)).unwrap();
    let feed = to_feed_event(decoded, now_ns()).unwrap();
    if let FeedEvent::Bar(b) = feed {
        assert_eq!(b.open, 150.0);
        assert_eq!(b.high, 155.0);
        assert_eq!(b.volume, 1000000.0);
    } else {
        panic!("Expected Bar");
    }
}

#[test]
fn tick_missing_bid_price_returns_malformed() {
    let event = MarketDataEvent {
        symbol: "AAPL".to_string(),
        event_type: MarketDataEventType::Tick,
        timestamp: "2026-05-08T10:00:00Z".to_string(),
        payload: serde_json::json!({
            "ask_price": 150.01,
        }),
    };

    let decoded = decode_event(&make_raw(event)).unwrap();
    let result = to_feed_event(decoded, now_ns());
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), MarketDataError::Malformed(_)));
}

#[test]
fn timestamp_conversion_correct() {
    let ns = parse_timestamp_ns("2026-05-08T10:00:00Z").unwrap();
    assert_eq!(ns, 1778234400000000000u64);
}

#[test]
fn invalid_timestamp_returns_malformed() {
    let result = parse_timestamp_ns("unknown");
    assert!(result.is_err());
}

fn now_ns() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64
}
