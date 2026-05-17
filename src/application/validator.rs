use crate::domain::*;

pub struct Validator {
    pub max_clock_skew_ms: u64,
    pub max_stale_age_ms: u64,
    pub crossed_market_tolerance: f64,
}

impl Default for Validator {
    fn default() -> Self {
        Self {
            max_clock_skew_ms: 5000,
            max_stale_age_ms: 60_000,
            crossed_market_tolerance: 0.001,
        }
    }
}

impl Validator {
    pub fn validate(&self, event: &FeedEvent, now_ns: u64) -> Result<(), MarketDataError> {
        match event {
            FeedEvent::Tick(t) => self.validate_tick(t, now_ns),
            FeedEvent::Trade(t) => self.validate_trade(t, now_ns),
            FeedEvent::Bar(b) => self.validate_bar(b, now_ns),
            FeedEvent::Alert(_) => Ok(()),
        }
    }

    fn validate_tick(&self, t: &NormalizedTick, now_ns: u64) -> Result<(), MarketDataError> {
        if t.symbol.is_empty() {
            return Err(MarketDataError::Invalid("empty symbol".into()));
        }
        if t.bid_price <= 0.0 {
            return Err(MarketDataError::Invalid(format!("bid <= 0: {}", t.bid_price)));
        }
        if t.ask_price <= 0.0 {
            return Err(MarketDataError::Invalid(format!("ask <= 0: {}", t.ask_price)));
        }
        let tol = t.ask_price * self.crossed_market_tolerance;
        if t.bid_price > t.ask_price + tol {
            return Err(MarketDataError::Invalid(format!(
                "crossed market: bid={} ask={} tol={}", t.bid_price, t.ask_price, tol
            )));
        }
        self.check_ts(t.timestamp_ns, now_ns, &t.symbol)
    }

    fn validate_trade(&self, t: &NormalizedTrade, now_ns: u64) -> Result<(), MarketDataError> {
        if t.symbol.is_empty() {
            return Err(MarketDataError::Invalid("empty symbol".into()));
        }
        if t.price <= 0.0 {
            return Err(MarketDataError::Invalid(format!("price <= 0: {}", t.price)));
        }
        if t.size <= 0.0 {
            return Err(MarketDataError::Invalid(format!("size <= 0: {}", t.size)));
        }
        self.check_ts(t.timestamp_ns, now_ns, &t.symbol)
    }

    fn validate_bar(&self, b: &Bar, now_ns: u64) -> Result<(), MarketDataError> {
        if b.symbol.is_empty() {
            return Err(MarketDataError::Invalid("empty symbol".into()));
        }
        if b.open <= 0.0 || b.high <= 0.0 || b.low <= 0.0 || b.close <= 0.0 {
            return Err(MarketDataError::Invalid("bar OHLC must be > 0".into()));
        }
        if b.high < b.low {
            return Err(MarketDataError::Invalid(format!(
                "bar high < low: {} < {}", b.high, b.low
            )));
        }
        self.check_ts(b.timestamp_ns, now_ns, &b.symbol)
    }

    fn check_ts(&self, ts_ns: u64, now_ns: u64, symbol: &str) -> Result<(), MarketDataError> {
        let skew = self.max_clock_skew_ms * 1_000_000;
        if ts_ns > now_ns + skew {
            return Err(MarketDataError::Invalid(format!(
                "{}: timestamp {} too far in future (now={})", symbol, ts_ns, now_ns
            )));
        }
        let stale = self.max_stale_age_ms * 1_000_000;
        if ts_ns + stale < now_ns {
            return Err(MarketDataError::Invalid(format!(
                "{}: timestamp {} stale (now={})", symbol, ts_ns, now_ns
            )));
        }
        Ok(())
    }
}
