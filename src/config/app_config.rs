pub struct AppConfig {
    pub gateway_pub_endpoint: String,
    pub publish_endpoint: String,
    pub heartbeat_timeout_ms: u64,
    pub latency_alert_threshold_ms: f64,
    pub max_clock_skew_ms: u64,
    pub max_stale_age_ms: u64,
    pub crossed_market_tolerance: f64,
    pub journal_db_path: String,
    pub health_port: u16,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            gateway_pub_endpoint: std::env::var("GATEWAY_PUB_ENDPOINT")
                .unwrap_or_else(|_| "tcp://127.0.0.1:5556".into()),
            publish_endpoint: std::env::var("PUBLISH_ENDPOINT")
                .unwrap_or_else(|_| "tcp://127.0.0.1:5557".into()),
            heartbeat_timeout_ms: std::env::var("HEARTBEAT_TIMEOUT_MS")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(500),
            latency_alert_threshold_ms: std::env::var("LATENCY_ALERT_THRESHOLD_MS")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(100.0),
            max_clock_skew_ms: std::env::var("MAX_CLOCK_SKEW_MS")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(5000),
            max_stale_age_ms: std::env::var("MAX_STALE_AGE_MS")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(60_000),
            crossed_market_tolerance: std::env::var("CROSSED_MARKET_TOLERANCE")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(0.001),
            journal_db_path: std::env::var("JOURNAL_DB_PATH")
                .unwrap_or_else(|_| "market_data_journal.db".into()),
            health_port: std::env::var("HEALTH_PORT")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(9091),
        }
    }
}
