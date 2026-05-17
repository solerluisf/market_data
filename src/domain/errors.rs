use std::fmt;

#[derive(Debug, Clone)]
pub enum MarketDataError {
    Malformed(String),
    Invalid(String),
    JournalError(String),
    PublishError(String),
    SubscribeError(String),
}

impl fmt::Display for MarketDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MarketDataError::Malformed(msg) => write!(f, "Malformed: {}", msg),
            MarketDataError::Invalid(msg) => write!(f, "Invalid: {}", msg),
            MarketDataError::JournalError(msg) => write!(f, "Journal error: {}", msg),
            MarketDataError::PublishError(msg) => write!(f, "Publish error: {}", msg),
            MarketDataError::SubscribeError(msg) => write!(f, "Subscribe error: {}", msg),
        }
    }
}

impl std::error::Error for MarketDataError {}
