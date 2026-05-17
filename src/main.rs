mod adapters;
mod application;
mod config;
mod domain;
mod infra;
mod ports;

use std::sync::Arc;
use tracing::info;

use config::app_config::AppConfig;
use application::{MarketDataService, Validator, FeedMonitor};
use ports::*;
use adapters::raw_feed_subscriber::RawFeedSubscriber;
use adapters::normalized_publisher::NormalizedPublisher;
use adapters::heartbeat_publisher;
use adapters::journal_storage::JournalStorage;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("market_data_service=info".parse().unwrap()),
        )
        .init();

    let cfg = AppConfig::from_env();
    info!("config: gateway={} publish={} port={}",
        cfg.gateway_pub_endpoint, cfg.publish_endpoint, cfg.health_port);

    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);

    let health_reporter: Arc<dyn IHealthReporter> = Arc::new(SimpleHealthReporter::new());

    let (raw_feed, raw_feed_handle) = RawFeedSubscriber::spawn(&cfg.gateway_pub_endpoint);
    let raw_feed: Arc<dyn IRawFeedPort> = Arc::new(raw_feed);

    let (publisher, publisher_handle) = NormalizedPublisher::spawn(&cfg.publish_endpoint);
    let publisher: Arc<dyn INormalizedPublisher> = Arc::new(publisher);

    let journal: Arc<dyn IJournalPort> = Arc::new(JournalStorage::new());

    let validator = Validator {
        max_clock_skew_ms: cfg.max_clock_skew_ms,
        max_stale_age_ms: cfg.max_stale_age_ms,
        crossed_market_tolerance: cfg.crossed_market_tolerance,
    };

    let feed_monitor = FeedMonitor::new(
        cfg.latency_alert_threshold_ms,
        95.0,
        Box::new(ArcHealthReporter(Arc::clone(&health_reporter))),
    );

    let service = MarketDataService::new(
        validator,
        feed_monitor,
        Arc::clone(&raw_feed),
        Arc::clone(&publisher),
        Arc::clone(&journal),
    );

    let shutdown_rx_main = shutdown_rx.clone();

    let http_handle = infra::http_server::spawn_http_server(
        cfg.health_port,
        Arc::clone(&health_reporter),
        shutdown_rx.clone(),
    );

    let heartbeat_handle = heartbeat_publisher::spawn_heartbeat_actor(
        "service.market_data.health".to_string(),
        Box::new(ArcHealthReporter(Arc::clone(&health_reporter))),
        shutdown_rx.clone(),
    );

    let service_handle = tokio::spawn(async move {
        service.run(shutdown_rx_main).await;
    });

    info!("Market Data Service started");

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            info!("Ctrl-C received, shutting down");
        }
    }

    let _ = shutdown_tx.send(true);

    let _ = tokio::join!(
        service_handle,
        http_handle,
        heartbeat_handle,
        raw_feed_handle,
        publisher_handle,
    );

    info!("Market Data Service stopped");
}

use std::collections::HashMap;
use std::sync::Mutex;
use domain::{FeedHealth};

struct SimpleHealthReporter {
    states: Mutex<HashMap<String, FeedHealth>>,
}

impl SimpleHealthReporter {
    fn new() -> Self {
        Self { states: Mutex::new(HashMap::new()) }
    }
}

impl IHealthReporter for SimpleHealthReporter {
    fn update(&self, health: FeedHealth) {
        let mut states = self.states.lock().unwrap();
        states.insert(health.symbol.clone(), health);
    }
    fn get_all(&self) -> Vec<FeedHealth> {
        let states = self.states.lock().unwrap();
        states.values().cloned().collect()
    }
}

struct ArcHealthReporter(Arc<dyn IHealthReporter>);

impl IHealthReporter for ArcHealthReporter {
    fn update(&self, health: FeedHealth) {
        self.0.update(health);
    }
    fn get_all(&self) -> Vec<FeedHealth> {
        self.0.get_all()
    }
}
