use axum::{extract::State, routing::{get, post}, Json, Router};
use chrono::Utc;
use config::AppConfig;
use contracts::{MarketSnapshot, OrderDraft, RiskCheckRequest, RiskDecision};
use serde_json::json;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::time;
use tracing::{error, info, warn};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    config: AppConfig,
    nats: async_nats::Client,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    info!("Starting risk-service...");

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

    let nats_client = match async_nats::connect(&config.nats_url).await {
        Ok(client) => {
            info!("risk-service connected to NATS");
            client
        }
        Err(e) => {
            error!("Failed to connect to NATS: {}", e);
            std::process::exit(1);
        }
    };

    let state = Arc::new(AppState {
        config,
        nats: nats_client,
    });

    let app = Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .route("/risk/check", post(risk_check))
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8003".to_string());
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();
    info!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn risk_check(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RiskCheckRequest>,
) -> Json<RiskDecision> {
    let decision = evaluate_risk(&state.config, &req);

    // Publish risk decision event (best effort)
    let event = contracts::CanonicalEvent {
        event_id: Uuid::new_v4(),
        event_type: "risk.decision.created.v1".to_string(),
        schema_version: 1,
        source: "risk-service".to_string(),
        source_event_id: Some(req.draft.ticker.clone()),
        source_time: Utc::now(),
        ingestion_time: Utc::now(),
        processing_time: Utc::now(),
        correlation_id: Uuid::new_v4(),
        payload: decision.clone(),
    };

    if let Ok(json) = serde_json::to_vec(&event) {
        let subject = "risk.decision";
        if let Err(e) = state.nats.publish(subject, bytes::Bytes::from(json)).await {
            warn!("Failed to publish risk decision: {}", e);
        }
    }

    Json(decision)
}

fn evaluate_risk(cfg: &AppConfig, req: &RiskCheckRequest) -> RiskDecision {
    let mut failed: Vec<String> = vec![];
    let mut evaluated: Vec<String> = vec![];
    let draft = &req.draft;
    let market = &req.market;

    // 1. Max contracts
    evaluated.push("max_contracts_per_order".to_string());
    if draft.quantity > cfg.max_contracts_per_order {
        failed.push("max_contracts_per_order".to_string());
    }

    // 2. Spread check (using market snapshot)
    evaluated.push("max_spread_cents".to_string());
    let spread = (market.yes_ask - market.yes_bid).max(0);
    if spread > cfg.max_spread_cents as i64 {
        failed.push("max_spread_cents".to_string());
    }

    // 3. Data freshness (last_update_ms is age in ms, or timestamp? we treat as age for simplicity in slice)
    evaluated.push("max_market_data_age_ms".to_string());
    // If caller passes age as last_update_ms (positive age), or we can compute but here we take as "age_ms provided"
    let age_ms = market.last_update_ms.max(0) as u64;
    if age_ms > cfg.max_market_data_age_ms {
        failed.push("max_market_data_age_ms".to_string());
    }

    // 4. Max loss per order (rough: qty * price as max downside for this contract)
    evaluated.push("max_loss_per_order_cents".to_string());
    let exposure = (draft.quantity as i64).saturating_mul(draft.price_cents);
    if exposure > cfg.max_loss_per_order_cents as i64 {
        failed.push("max_loss_per_order_cents".to_string());
    }

    let approved = failed.is_empty();
    let msg = if approved {
        Some("Risk checks passed".to_string())
    } else {
        Some(format!("Rejected: {}", failed.join(", ")))
    };

    RiskDecision {
        decision: if approved { "approved".to_string() } else { "rejected".to_string() },
        failed_rules: failed,
        rules_evaluated: evaluated,
        estimated_exposure_cents: exposure,
        message: msg,
    }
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
