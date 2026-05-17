use async_trait::async_trait;
use crate::domain::{FeedEvent, MarketDataError};

#[async_trait]
pub trait INormalizedPublisher: Send + Sync {
    async fn publish(&self, event: &FeedEvent) -> Result<(), MarketDataError>;
}
