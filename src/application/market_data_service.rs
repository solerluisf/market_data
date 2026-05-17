use std::sync::Arc;
use crate::application::decoder::{decode_event, to_feed_event};
use crate::application::validator::Validator;
use crate::application::feed_monitor::FeedMonitor;
use crate::domain::*;
use crate::ports::*;

pub struct MarketDataService {
    pub validator: Validator,
    pub feed_monitor: FeedMonitor,
    raw_feed: Arc<dyn IRawFeedPort>,
    publisher: Arc<dyn INormalizedPublisher>,
    journal: Arc<dyn IJournalPort>,
}

impl MarketDataService {
    pub fn new(
        validator: Validator,
        feed_monitor: FeedMonitor,
        raw_feed: Arc<dyn IRawFeedPort>,
        publisher: Arc<dyn INormalizedPublisher>,
        journal: Arc<dyn IJournalPort>,
    ) -> Self {
        Self {
            validator,
            feed_monitor,
            raw_feed,
            publisher,
            journal,
        }
    }

    pub async fn run(self, mut shutdown_rx: tokio::sync::watch::Receiver<bool>) {
        tracing::info!("MarketDataService starting");
        loop {
            tokio::select! {
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() { break; }
                }
                result = self.raw_feed.recv() => {
                    match result {
                        Some(raw) => {
                            if let Err(e) = self.process_one(raw).await {
                                tracing::warn!("process_one error: {}", e);
                            }
                        }
                        None => {
                            tracing::info!("Raw feed closed");
                            break;
                        }
                    }
                }
            }
        }
        tracing::info!("MarketDataService stopped");
    }

    pub async fn process_one(&self, raw: RawFeedMessage) -> Result<(), MarketDataError> {
        let event = decode_event(&raw)?;
        let received_ns = raw.received_ns;
        let symbol = extract_symbol(&raw.topic);

        let feed_event = match to_feed_event(event, received_ns) {
            Ok(e) => e,
            Err(e) => {
                tracing::warn!("decode failed: symbol={:?} error={}", symbol, e);
                if let Some(s) = &symbol { self.feed_monitor.record_rejected(s); }
                return Err(e);
            }
        };

        let now_ns = current_time_ns();
        if let Err(e) = self.validator.validate(&feed_event, now_ns) {
            tracing::warn!("validation rejected: symbol={:?} error={}", symbol, e);
            if let Some(s) = &symbol { self.feed_monitor.record_rejected(s); }
            return Err(e);
        }

        let alerts = self.feed_monitor.on_event(&feed_event, received_ns);

        if let Err(e) = self.journal.append(&feed_event).await {
            tracing::error!("journal append failed: {}", e);
        }

        if let Err(e) = self.publisher.publish(&feed_event).await {
            tracing::error!("publish failed: {}", e);
        }

        for alert in alerts {
            let alert_event = FeedEvent::Alert(alert);
            let _ = self.publisher.publish(&alert_event).await;
        }

        Ok(())
    }
}

fn extract_symbol(topic: &str) -> Option<String> {
    topic.strip_prefix("market_data.").map(String::from)
}

fn current_time_ns() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64
}
