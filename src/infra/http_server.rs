use std::sync::Arc;
use axum::Router;
use crate::ports::IHealthReporter;

pub fn spawn_http_server(
    port: u16,
    health_reporter: Arc<dyn IHealthReporter>,
    shutdown_rx: tokio::sync::watch::Receiver<bool>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let router = Router::new()
            .route("/health", axum::routing::get({
                let hr = Arc::clone(&health_reporter);
                move || health_handler(hr)
            }));

        let addr = format!("0.0.0.0:{}", port);
        let listener = match tokio::net::TcpListener::bind(&addr).await {
            Ok(l) => l,
            Err(e) => {
                tracing::error!("HTTP server bind failed: {}", e);
                return;
            }
        };

        tracing::info!("HTTP server on {}", addr);

        let mut shutdown = shutdown_rx;
        tokio::select! {
            result = axum::serve(listener, router) => {
                if let Err(e) = result { tracing::error!("HTTP server error: {}", e); }
            }
            _ = shutdown.changed() => {
                if *shutdown.borrow() { tracing::info!("HTTP server stopping"); }
            }
        }
    })
}

async fn health_handler(
    hr: Arc<dyn IHealthReporter>,
) -> axum::Json<HealthResponse> {
    let states = hr.get_all();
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

    axum::Json(HealthResponse {
        timestamp_ms: current_time_ms(),
        overall_status: overall.to_string(),
        symbols_healthy: healthy,
        symbols_degraded: degraded,
        symbols_lost: lost,
    })
}

use serde::Serialize;

#[derive(Serialize)]
struct HealthResponse {
    timestamp_ms: u64,
    overall_status: String,
    symbols_healthy: u32,
    symbols_degraded: u32,
    symbols_lost: u32,
}

fn current_time_ms() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64
}
