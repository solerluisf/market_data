use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedHealth {
    pub symbol: String,
    pub status: HealthStatus,
    pub last_received_ns: u64,
    pub events_received: u64,
    pub events_rejected: u64,
    pub latency_p99_ms: f64,
    pub health_pct: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Lost,
}
