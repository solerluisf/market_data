use std::collections::HashMap;
use std::sync::Mutex;
use crate::domain::*;
use crate::ports::IHealthReporter;

pub struct FeedMonitor {
    per_symbol: Mutex<HashMap<String, SymbolState>>,
    pub latency_alert_threshold_ms: f64,
    pub health_window_size: usize,
    pub degraded_threshold_pct: f64,
    health_reporter: Box<dyn IHealthReporter>,
}

struct SymbolState {
    last_received_ns: u64,
    events_received: u64,
    events_rejected: u64,
    latency_samples: Vec<f64>,
    valid_count: u64,
}

impl SymbolState {
    fn new(now_ns: u64) -> Self {
        Self {
            last_received_ns: now_ns,
            events_received: 0,
            events_rejected: 0,
            latency_samples: Vec::new(),
            valid_count: 0,
        }
    }

    fn health_pct(&self) -> f64 {
        let total = self.events_received + self.events_rejected;
        if total == 0 { return 100.0; }
        (self.valid_count as f64 / total as f64) * 100.0
    }

    fn latency_p99(&self) -> f64 {
        if self.latency_samples.is_empty() { return 0.0; }
        let mut s = self.latency_samples.clone();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let idx = ((s.len() as f64) * 0.99) as usize;
        s[idx.min(s.len() - 1)]
    }
}

impl FeedMonitor {
    pub fn new(
        latency_alert_threshold_ms: f64,
        degraded_threshold_pct: f64,
        health_reporter: Box<dyn IHealthReporter>,
    ) -> Self {
        Self {
            per_symbol: Mutex::new(HashMap::new()),
            latency_alert_threshold_ms,
            health_window_size: 1000,
            degraded_threshold_pct,
            health_reporter,
        }
    }

    pub fn on_event(&self, event: &FeedEvent, received_ns: u64) -> Vec<FeedAlert> {
        let mut alerts = Vec::new();
        let symbol = match event {
            FeedEvent::Tick(t) => &t.symbol,
            FeedEvent::Trade(t) => &t.symbol,
            FeedEvent::Bar(b) => &b.symbol,
            FeedEvent::Alert(_) => return alerts,
        };

        let mut states = self.per_symbol.lock().unwrap();
        let state = states.entry(symbol.clone())
            .or_insert_with(|| SymbolState::new(received_ns));
        state.last_received_ns = received_ns;
        state.events_received += 1;
        state.valid_count += 1;

        let ts_ns = match event {
            FeedEvent::Tick(t) => t.timestamp_ns,
            FeedEvent::Trade(t) => t.timestamp_ns,
            FeedEvent::Bar(b) => b.timestamp_ns,
            _ => return alerts,
        };

        let latency_ms = (received_ns.saturating_sub(ts_ns)) as f64 / 1_000_000.0;
        state.latency_samples.push(latency_ms);
        if state.latency_samples.len() > self.health_window_size {
            state.latency_samples.drain(..state.latency_samples.len() - self.health_window_size);
        }

        if latency_ms > self.latency_alert_threshold_ms {
            alerts.push(FeedAlert::LatencySpike {
                symbol: symbol.clone(),
                latency_ms,
                threshold_ms: self.latency_alert_threshold_ms,
            });
        }

        let hp = state.health_pct();
        if hp < self.degraded_threshold_pct {
            alerts.push(FeedAlert::HealthDegraded {
                symbol: symbol.clone(),
                health_pct: hp,
            });
        }

        self.health_reporter.update(FeedHealth {
            symbol: symbol.clone(),
            status: if hp >= self.degraded_threshold_pct {
                HealthStatus::Healthy
            } else {
                HealthStatus::Degraded
            },
            last_received_ns: state.last_received_ns,
            events_received: state.events_received,
            events_rejected: state.events_rejected,
            latency_p99_ms: state.latency_p99(),
            health_pct: hp,
        });

        alerts
    }

    pub fn check_timeouts(&self, now_ns: u64, heartbeat_timeout_ms: u64) -> Vec<FeedAlert> {
        let mut alerts = Vec::new();
        let timeout_ns = heartbeat_timeout_ms * 1_000_000;
        let mut states = self.per_symbol.lock().unwrap();
        for (symbol, state) in states.iter_mut() {
            if now_ns.saturating_sub(state.last_received_ns) > timeout_ns {
                alerts.push(FeedAlert::HeartbeatLost {
                    symbol: symbol.clone(),
                    last_received_ns: state.last_received_ns,
                });
                self.health_reporter.update(FeedHealth {
                    symbol: symbol.clone(),
                    status: HealthStatus::Lost,
                    last_received_ns: state.last_received_ns,
                    events_received: state.events_received,
                    events_rejected: state.events_rejected,
                    latency_p99_ms: state.latency_p99(),
                    health_pct: state.health_pct(),
                });
            }
        }
        alerts
    }

    pub fn record_rejected(&self, symbol: &str) {
        let mut states = self.per_symbol.lock().unwrap();
        if let Some(s) = states.get_mut(symbol) {
            s.events_rejected += 1;
        }
    }
}
