use serde_json::Value;
use crate::domain::*;
use crate::ports::RawFeedMessage;

pub fn decode_event(raw: &RawFeedMessage) -> Result<MarketDataEvent, MarketDataError> {
    let (event, _) = crate::adapters::wire_codec::decode_market_data_event(&raw.payload)
        .map_err(|e| MarketDataError::Malformed(format!("wire decode: {}", e)))?;
    Ok(event)
}

pub fn to_feed_event(event: MarketDataEvent, received_ns: u64) -> Result<FeedEvent, MarketDataError> {
    match event.event_type {
        MarketDataEventType::Tick | MarketDataEventType::BookUpdate => {
            to_tick(event, received_ns).map(FeedEvent::Tick)
        }
        MarketDataEventType::Trade => to_trade(event, received_ns).map(FeedEvent::Trade),
        MarketDataEventType::Bar => to_bar(event, received_ns).map(FeedEvent::Bar),
    }
}

fn to_tick(event: MarketDataEvent, received_ns: u64) -> Result<NormalizedTick, MarketDataError> {
    let p = &event.payload;
    Ok(NormalizedTick {
        symbol: event.symbol,
        bid_price: require_f64(p, "bid_price", "tick")?,
        ask_price: require_f64(p, "ask_price", "tick")?,
        bid_size: get_f64(p, "bid_size"),
        ask_size: get_f64(p, "ask_size"),
        bid_exchange: p.get("bid_exchange").and_then(|v| v.as_str()).map(String::from),
        ask_exchange: p.get("ask_exchange").and_then(|v| v.as_str()).map(String::from),
        conditions: get_string_array(p, "conditions"),
        tape: p.get("tape").and_then(|v| v.as_str()).map(String::from),
        timestamp_ns: parse_timestamp_ns(&event.timestamp)?,
        received_ns,
    })
}

fn to_trade(event: MarketDataEvent, received_ns: u64) -> Result<NormalizedTrade, MarketDataError> {
    let p = &event.payload;
    Ok(NormalizedTrade {
        symbol: event.symbol,
        price: require_f64(p, "price", "trade")?,
        size: require_f64(p, "size", "trade")?,
        exchange: p.get("exchange").and_then(|v| v.as_str()).map(String::from),
        conditions: get_string_array(p, "conditions"),
        tape: p.get("tape").and_then(|v| v.as_str()).map(String::from),
        trade_id: get_i64(p, "trade_id"),
        timestamp_ns: parse_timestamp_ns(&event.timestamp)?,
        received_ns,
    })
}

fn to_bar(event: MarketDataEvent, received_ns: u64) -> Result<Bar, MarketDataError> {
    let p = &event.payload;
    Ok(Bar {
        symbol: event.symbol,
        open: require_f64(p, "open", "bar")?,
        high: require_f64(p, "high", "bar")?,
        low: require_f64(p, "low", "bar")?,
        close: require_f64(p, "close", "bar")?,
        volume: require_f64(p, "volume", "bar")?,
        vwap: get_f64(p, "vwap"),
        trade_count: get_i64(p, "trades"),
        timestamp_ns: parse_timestamp_ns(&event.timestamp)?,
        received_ns,
    })
}

pub fn parse_timestamp_ns(ts: &str) -> Result<u64, MarketDataError> {
    use chrono::DateTime;
    let dt = DateTime::parse_from_rfc3339(ts)
        .map_err(|_| MarketDataError::Malformed(format!("invalid RFC3339: '{}'", ts)))?;
    dt.timestamp_nanos_opt()
        .map(|ns| ns as u64)
        .ok_or_else(|| MarketDataError::Malformed("timestamp out of range".into()))
}

fn get_f64(v: &Value, field: &str) -> Option<f64> {
    v.get(field).and_then(|val| val.as_f64())
}

fn require_f64(v: &Value, field: &str, ctx: &str) -> Result<f64, MarketDataError> {
    v.get(field)
        .and_then(|val| val.as_f64())
        .ok_or_else(|| MarketDataError::Malformed(format!("{}: missing '{}'", ctx, field)))
}

fn get_i64(v: &Value, field: &str) -> Option<i64> {
    v.get(field).and_then(|val| val.as_i64())
}

fn get_string_array(v: &Value, field: &str) -> Vec<String> {
    v.get(field)
        .and_then(|val| val.as_array())
        .map(|arr| arr.iter().filter_map(|i| i.as_str().map(String::from)).collect())
        .unwrap_or_default()
}
