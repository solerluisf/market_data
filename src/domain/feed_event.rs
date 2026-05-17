use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FeedEvent {
    Tick(NormalizedTick),
    Trade(NormalizedTrade),
    Bar(Bar),
    Alert(FeedAlert),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedTick {
    pub symbol: String,
    pub bid_price: f64,
    pub ask_price: f64,
    pub bid_size: Option<f64>,
    pub ask_size: Option<f64>,
    pub bid_exchange: Option<String>,
    pub ask_exchange: Option<String>,
    pub conditions: Vec<String>,
    pub tape: Option<String>,
    pub timestamp_ns: u64,
    pub received_ns: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedTrade {
    pub symbol: String,
    pub price: f64,
    pub size: f64,
    pub exchange: Option<String>,
    pub conditions: Vec<String>,
    pub tape: Option<String>,
    pub trade_id: Option<i64>,
    pub timestamp_ns: u64,
    pub received_ns: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bar {
    pub symbol: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
    pub vwap: Option<f64>,
    pub trade_count: Option<i64>,
    pub timestamp_ns: u64,
    pub received_ns: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FeedAlert {
    LatencySpike {
        symbol: String,
        latency_ms: f64,
        threshold_ms: f64,
    },
    HeartbeatLost {
        symbol: String,
        last_received_ns: u64,
    },
    HealthDegraded {
        symbol: String,
        health_pct: f64,
    },
}
