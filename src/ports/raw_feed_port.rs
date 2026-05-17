#[derive(Clone)]
pub struct RawFeedMessage {
    pub topic: String,
    pub payload: Vec<u8>,
    pub received_ns: u64,
}

#[async_trait::async_trait]
pub trait IRawFeedPort: Send + Sync {
    async fn recv(&self) -> Option<RawFeedMessage>;
}
