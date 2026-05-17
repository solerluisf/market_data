use tokio::sync::mpsc;
use crate::domain::*;
use crate::ports::INormalizedPublisher;
use crate::adapters::wire_codec::encode_msgpack;

pub struct NormalizedPublisher {
    tx: mpsc::Sender<FeedEvent>,
}

#[async_trait::async_trait]
impl INormalizedPublisher for NormalizedPublisher {
    async fn publish(&self, event: &FeedEvent) -> Result<(), MarketDataError> {
        self.tx.send(event.clone()).await
            .map_err(|_| MarketDataError::PublishError("channel closed".into()))
    }
}

impl NormalizedPublisher {
    pub fn spawn(endpoint: impl Into<String>) -> (Self, tokio::task::JoinHandle<()>) {
        let endpoint = endpoint.into();
        let (tx, rx) = mpsc::channel(256);
        let handle = tokio::spawn(publisher_actor(endpoint, rx));
        (Self { tx }, handle)
    }
}

enum ZmqSendMsg {
    Send { topic: String, payload: Vec<u8> },
    Shutdown,
}

async fn publisher_actor(endpoint: String, mut rx: mpsc::Receiver<FeedEvent>) {
    let (zmq_tx, zmq_rx) = std::sync::mpsc::channel::<ZmqSendMsg>();

    let zmq_thread = std::thread::spawn(move || {
        let ctx = zmq::Context::new();
        let socket = match ctx.socket(zmq::PUB) {
            Ok(s) => s,
            Err(e) => {
                tracing::error!("Failed to create ZMQ PUB: {}", e);
                return;
            }
        };

        if let Err(e) = socket.bind(&endpoint) {
            tracing::error!("Failed to bind PUB to {}: {}", endpoint, e);
            return;
        }

        tracing::info!("NormalizedPublisher bound to {}", endpoint);

        loop {
            match zmq_rx.recv() {
                Ok(ZmqSendMsg::Send { topic, payload }) => {
                    let _ = socket.send(&topic, zmq::SNDMORE);
                    let _ = socket.send(&payload, 0);
                }
                Ok(ZmqSendMsg::Shutdown) | Err(_) => break,
            }
        }
    });

    while let Some(event) = rx.recv().await {
        let topic = match &event {
            FeedEvent::Tick(t) => format!("service.market_data.tick.{}", t.symbol),
            FeedEvent::Trade(t) => format!("service.market_data.trade.{}", t.symbol),
            FeedEvent::Bar(b) => format!("service.market_data.bar.{}", b.symbol),
            FeedEvent::Alert(_) => "service.market_data.alert".to_string(),
        };

        let payload = match encode_msgpack(&event) {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!("encode failed: {}", e);
                continue;
            }
        };

        if zmq_tx.send(ZmqSendMsg::Send { topic, payload }).is_err() {
            break;
        }
    }

    let _ = zmq_tx.send(ZmqSendMsg::Shutdown);
    let _ = zmq_thread.join();
}
