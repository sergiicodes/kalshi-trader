use axum::{routing::get, Json, Router};
use config::AppConfig;
use serde_json::json;
use std::net::SocketAddr;
use tracing::{error, info};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    info!("Starting execution-service...");

    let config = match AppConfig::load() {
        Ok(cfg) => cfg,
        Err(e) => {
            error!("{}", e);
            std::process::exit(1);
        }
    };

    info!(
        "Configuration loaded successfully in {} mode",
        config.app_mode
    );

    let app = Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready));

    let port = std::env::var("PORT").unwrap_or_else(|_| "8002".to_string());
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();
    info!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_live() -> Json<serde_json::Value> {
    Json(json!({
        "status": "UP",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

async fn health_ready() -> Json<serde_json::Value> {
    Json(json!({
        "status": "READY",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}
