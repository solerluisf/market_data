use crate::ports::{IRawFeedPort, RawFeedMessage};

pub struct RawFeedSubscriber {
    rx: tokio::sync::Mutex<tokio::sync::mpsc::Receiver<RawFeedMessage>>,
}

impl RawFeedSubscriber {
    pub fn spawn(endpoint: impl Into<String>) -> (Self, tokio::task::JoinHandle<()>) {
        let endpoint = endpoint.into();
        let (tx, rx) = tokio::sync::mpsc::channel(256);
        let handle = tokio::spawn(subscriber_actor(endpoint, tx));
        let subscriber = Self {
            rx: tokio::sync::Mutex::new(rx),
        };
        (subscriber, handle)
    }
}

#[async_trait::async_trait]
impl IRawFeedPort for RawFeedSubscriber {
    async fn recv(&self) -> Option<RawFeedMessage> {
        let mut rx = self.rx.lock().await;
        rx.recv().await
    }
}

async fn subscriber_actor(endpoint: String, tx: tokio::sync::mpsc::Sender<RawFeedMessage>) {
    let ctx = zmq::Context::new();
    let socket = match ctx.socket(zmq::SUB) {
        Ok(s) => s,
        Err(e) => {
            tracing::error!("Failed to create ZMQ SUB socket: {}", e);
            return;
        }
    };

    if let Err(e) = socket.connect(&endpoint) {
        tracing::error!("Failed to connect SUB to {}: {}", endpoint, e);
        return;
    }

    if let Err(e) = socket.set_subscribe(b"market_data.") {
        tracing::error!("Failed to set subscribe filter: {}", e);
        return;
    }

    tracing::info!("RawFeedSubscriber connected to {}", endpoint);

    loop {
        let topic_bytes = match socket.recv_bytes(0) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!("ZMQ recv error: {}", e);
                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                continue;
            }
        };
        let topic = String::from_utf8_lossy(&topic_bytes).to_string();

        let payload = match socket.recv_bytes(0) {
            Ok(b) => b,
            Err(e) => {
                tracing::warn!("ZMQ recv payload error: {}", e);
                continue;
            }
        };

        let received_ns = current_time_ns();

        if tx.send(RawFeedMessage { topic, payload, received_ns }).await.is_err() {
            tracing::info!("RawFeedSubscriber: receiver dropped");
            break;
        }
    }
}

fn current_time_ns() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64
}
