use async_trait::async_trait;
use crate::domain::{FeedEvent, MarketDataError};

#[async_trait]
pub trait IJournalPort: Send + Sync {
    async fn append(&self, event: &FeedEvent) -> Result<(), MarketDataError>;
}
