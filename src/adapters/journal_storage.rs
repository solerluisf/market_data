use redb::{Database, TableDefinition};
use std::sync::Arc;
use crate::domain::{FeedEvent, MarketDataError};
use crate::ports::IJournalPort;

const FEED_EVENTS_TABLE: TableDefinition<&str, &str> = TableDefinition::new("feed_events");

pub struct JournalStorage {
    db: Arc<Database>,
}

impl JournalStorage {
    pub fn new() -> Self {
        let path = std::env::var("JOURNAL_DB_PATH")
            .unwrap_or_else(|_| "market_data_journal.db".into());

        let db = match Database::create(&path) {
            Ok(db) => {
                tracing::info!("JournalStorage opened at {}", path);
                db
            }
            Err(e) => {
                tracing::warn!("Failed to open Redb at {}: {}", path, e);
                let backup = format!("{}.backup", path);
                let _ = std::fs::rename(&path, &backup);
                Database::create(&path).expect("Failed to create journal db")
            }
        };

        Self { db: Arc::new(db) }
    }
}

impl Default for JournalStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl IJournalPort for JournalStorage {
    async fn append(&self, event: &FeedEvent) -> Result<(), MarketDataError> {
        let now = chrono::Utc::now().timestamp_millis();
        let symbol = match event {
            FeedEvent::Tick(t) => &t.symbol,
            FeedEvent::Trade(t) => &t.symbol,
            FeedEvent::Bar(b) => &b.symbol,
            FeedEvent::Alert(_) => "alert",
        };
        let key = format!("{}:{}", now, symbol);
        let payload = serde_json::to_string(event)
            .map_err(|e| MarketDataError::JournalError(format!("serialize: {}", e)))?;

        let txn = self.db.begin_write()
            .map_err(|e| MarketDataError::JournalError(format!("begin write: {}", e)))?;
        {
            let mut table = txn.open_table(FEED_EVENTS_TABLE)
                .map_err(|e| MarketDataError::JournalError(format!("open table: {}", e)))?;
            table.insert(key.as_str(), payload.as_str())
                .map_err(|e| MarketDataError::JournalError(format!("insert: {}", e)))?;
        }
        txn.commit()
            .map_err(|e| MarketDataError::JournalError(format!("commit: {}", e)))?;

        Ok(())
    }
}
