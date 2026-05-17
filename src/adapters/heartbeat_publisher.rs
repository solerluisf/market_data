use serde::Serialize;
use crate::ports::IHealthReporter;

#[derive(Debug, Clone, Serialize)]
pub struct HeartbeatMessage {
    pub timestamp_ms: u64,
    pub overall_status: String,
    pub symbols_healthy: u32,
    pub symbols_degraded: u32,
    pub symbols_lost: u32,
}

pub fn spawn_heartbeat_actor(
    endpoint: String,
    health_reporter: Box<dyn IHealthReporter>,
    shutdown_rx: tokio::sync::watch::Receiver<bool>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let ctx = zmq::Context::new();
        let socket = match ctx.socket(zmq::PUB) {
            Ok(s) => s,
            Err(e) => {
                tracing::error!("HeartbeatPublisher: socket create failed: {}", e);
                return;
            }
        };

        if let Err(e) = socket.bind(&endpoint) {
            tracing::error!("HeartbeatPublisher: bind failed: {}", e);
            return;
        }

        tracing::info!("HeartbeatPublisher bound to {}", endpoint);

        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(1));
        let mut shutdown = shutdown_rx;

        loop {
            tokio::select! {
                _ = interval.tick() => {
                    let states = health_reporter.get_all();
                    let mut healthy = 0u32;
                    let mut degraded = 0u32;
                    let mut lost = 0u32;
                    for h in &states {
                        match h.status {
                            crate::domain::HealthStatus::Healthy => healthy += 1,
                            crate::domain::HealthStatus::Degraded => degraded += 1,
                            crate::domain::HealthStatus::Lost => lost += 1,
                        }
                    }

                    let overall = if lost > 0 { "critical" } else if degraded > 0 { "degraded" } else { "healthy" };

                    let msg = HeartbeatMessage {
                        timestamp_ms: current_time_ms(),
                        overall_status: overall.to_string(),
                        symbols_healthy: healthy,
                        symbols_degraded: degraded,
                        symbols_lost: lost,
                    };

                    let topic = "service.market_data.health";
                    let payload = match serde_json::to_vec(&msg) {
                        Ok(p) => p,
                        Err(e) => {
                            tracing::warn!("HeartbeatPublisher: serialize failed: {}", e);
                            continue;
                        }
                    };

                    let _ = socket.send(topic, zmq::SNDMORE);
                    let _ = socket.send(&payload, 0);
                }
                _ = shutdown.changed() => {
                    if *shutdown.borrow() { break; }
                }
            }
        }

        tracing::info!("HeartbeatPublisher stopped");
    })
}

fn current_time_ms() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64
}
