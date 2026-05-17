use ::market_data_service::application::FeedMonitor;
use ::market_data_service::domain::*;
use ::market_data_service::ports::IHealthReporter;
use std::sync::{Arc, Mutex};

struct TestReporter {
    updates: Mutex<Vec<FeedHealth>>,
}

impl TestReporter {
    fn new() -> Self {
        Self { updates: Mutex::new(Vec::new()) }
    }

    fn get_all(&self) -> Vec<FeedHealth> {
        self.updates.lock().unwrap().clone()
    }
}

impl IHealthReporter for TestReporter {
    fn update(&self, health: FeedHealth) {
        self.updates.lock().unwrap().push(health);
    }
    fn get_all(&self) -> Vec<FeedHealth> {
        self.updates.lock().unwrap().clone()
    }
}

struct SharedReporter(Arc<TestReporter>);

impl SharedReporter {
    fn new() -> (Self, Arc<TestReporter>) {
        let inner = Arc::new(TestReporter::new());
        (Self(Arc::clone(&inner)), inner)
    }
}

impl IHealthReporter for SharedReporter {
    fn update(&self, health: FeedHealth) {
        self.0.update(health);
    }
    fn get_all(&self) -> Vec<FeedHealth> {
        self.0.get_all()
    }
}

fn make_tick(symbol: &str, ts_ns: u64, received_ns: u64) -> FeedEvent {
    FeedEvent::Tick(NormalizedTick {
        symbol: symbol.to_string(),
        bid_price: 150.0,
        ask_price: 150.01,
        bid_size: None,
        ask_size: None,
        bid_exchange: None,
        ask_exchange: None,
        conditions: vec![],
        tape: None,
        timestamp_ns: ts_ns,
        received_ns,
    })
}

#[test]
fn latency_spike_detected() {
    let (shared, reporter) = SharedReporter::new();
    let monitor = FeedMonitor::new(100.0, 95.0, Box::new(shared));

    let ts_ns = 1000_000_000u64;
    let received_ns = ts_ns + 200_000_000u64;
    let event = make_tick("AAPL", ts_ns, received_ns);

    let alerts = monitor.on_event(&event, received_ns);
    assert!(alerts.iter().any(|a| matches!(a, FeedAlert::LatencySpike { .. })));
    assert!(!reporter.get_all().is_empty());
}

#[test]
fn normal_latency_no_alert() {
    let (shared, reporter) = SharedReporter::new();
    let monitor = FeedMonitor::new(100.0, 95.0, Box::new(shared));

    let ts_ns = 1000_000_000u64;
    let received_ns = ts_ns + 5_000_000u64;
    let event = make_tick("AAPL", ts_ns, received_ns);

    let alerts = monitor.on_event(&event, received_ns);
    assert!(!alerts.iter().any(|a| matches!(a, FeedAlert::LatencySpike { .. })));
    assert!(!reporter.get_all().is_empty());
}

#[test]
fn heartbeat_lost_on_timeout() {
    let (shared, reporter) = SharedReporter::new();
    let monitor = FeedMonitor::new(100.0, 95.0, Box::new(shared));

    let now = 1000_000_000u64;
    let event = make_tick("AAPL", now, now);
    let _ = monitor.on_event(&event, now);

    let timeout = now + 200_000_000u64;
    let alerts = monitor.check_timeouts(timeout, 100);
    assert!(alerts.iter().any(|a| matches!(a, FeedAlert::HeartbeatLost { .. })));

    let states = reporter.get_all();
    assert!(states.iter().any(|s| s.status == HealthStatus::Lost));
}

#[test]
fn no_timeout_within_window() {
    let (shared, _reporter) = SharedReporter::new();
    let monitor = FeedMonitor::new(100.0, 95.0, Box::new(shared));

    let now = 1000_000_000u64;
    let event = make_tick("AAPL", now, now);
    let _ = monitor.on_event(&event, now);

    let check = now + 50_000_000u64;
    let alerts = monitor.check_timeouts(check, 100);
    assert!(alerts.is_empty());
}

#[test]
fn health_reporter_updated_on_event() {
    let (shared, reporter) = SharedReporter::new();
    let monitor = FeedMonitor::new(100.0, 95.0, Box::new(shared));

    let now = 1000_000_000u64;
    let event = make_tick("AAPL", now, now);
    let _ = monitor.on_event(&event, now);

    let states = reporter.get_all();
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].symbol, "AAPL");
    assert_eq!(states[0].events_received, 1);
}

#[test]
fn per_symbol_independent() {
    let (shared, reporter) = SharedReporter::new();
    let monitor = FeedMonitor::new(100.0, 95.0, Box::new(shared));

    let now = 1000_000_000u64;
    let _ = monitor.on_event(&make_tick("AAPL", now, now), now);
    let _ = monitor.on_event(&make_tick("TSLA", now, now), now);

    let states = reporter.get_all();
    assert_eq!(states.len(), 2);
}
