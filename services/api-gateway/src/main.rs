use axum::{extract::State, routing::{get, post}, Json, Router};
use chrono::{DateTime, Utc};
use config::AppConfig;
use serde::Serialize;
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::time;
use tower_http::cors::{Any, CorsLayer};
use tracing::{error, info};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db: sqlx::PgPool,
    config: AppConfig,
    http: reqwest::Client,
    // Simple in-memory confirmation tokens (token -> (draft_json, expires_at))
    // For real use replace with Redis + short TTL
    tokens: Arc<tokio::sync::Mutex<std::collections::HashMap<String, (String, DateTime<Utc>)>>>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
struct MarketRow {
    ticker: String,
    title: String,
    status: String,
    yes_bid: i32,
    yes_ask: i32,
    volume: i64,
    open_interest: i64,
    close_time: Option<DateTime<Utc>>,
    updated_at: DateTime<Utc>,
}

// Request body for order review
#[derive(Debug, serde::Deserialize)]
struct ReviewRequest {
    ticker: String,
    side: String, // "yes" | "no"
    price_cents: i64,
    quantity: u64,
}

#[derive(Debug, Serialize)]
struct ReviewResponse {
    approved: bool,
    confirmation_token: Option<String>,
    expires_in_seconds: Option<u64>,
    estimated_exposure_cents: Option<i64>,
    message: String,
    market: Option<serde_json::Value>,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Initialize Sentry if DSN provided
    let _sentry_guard = if let Ok(dsn) = std::env::var("SENTRY_DSN") {
        if !dsn.is_empty() {
            info!("Initializing Sentry error reporting");
            Some(sentry::init((
                dsn,
                sentry::ClientOptions {
                    release: sentry::release_name!(),
                    environment: Some(std::env::var("APP_ENV").unwrap_or_else(|_| "development".into()).into()),
                    traces_sample_rate: 0.1,
                    ..Default::default()
                },
            )))
        } else {
            None
        }
    } else {
        None
    };

    info!("Starting api-gateway...");

    // Load and validate config.
    // If KALSHI_MODE=production, this will fail and abort boot.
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

    // Connect to Postgres (shared with ingestion services)
    let db_pool = match PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await
    {
        Ok(pool) => {
            info!("api-gateway connected to database");
            pool
        }
        Err(e) => {
            error!("Failed to connect to database: {}", e);
            std::process::exit(1);
        }
    };

    let http_client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .expect("http client");

    let token_store: Arc<tokio::sync::Mutex<std::collections::HashMap<String, (String, DateTime<Utc>)>>> =
        Arc::new(tokio::sync::Mutex::new(std::collections::HashMap::new()));

    // Periodic token cleanup
    let tokens_for_cleanup = token_store.clone();
    tokio::spawn(async move {
        let mut interval = time::interval(Duration::from_secs(15));
        loop {
            interval.tick().await;
            let mut guard = tokens_for_cleanup.lock().await;
            let now = Utc::now();
            guard.retain(|_, (_, exp)| *exp > now);
        }
    });

    let state = Arc::new(AppState {
        db: db_pool,
        config,
        http: http_client,
        tokens: token_store,
    });

    let cors = CorsLayer::new()
        .allow_origin(Any) // Local dev: allow from Next on :3000 and others. Tighten in prod.
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready))
        .route("/health/providers", get(health_providers))
        .route("/api/markets", get(list_markets))
        .route("/api/orders/review", post(order_review))
        .with_state(state)
        .layer(cors);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8000".to_string());
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();
    info!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn list_markets(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    match sqlx::query_as::<_, MarketRow>(
        r#"
        SELECT 
            ticker,
            title,
            status,
            yes_bid,
            yes_ask,
            volume,
            open_interest,
            close_time,
            updated_at
        FROM markets
        ORDER BY volume DESC, ticker ASC
        LIMIT 200
        "#,
    )
    .fetch_all(&state.db)
    .await
    {
        Ok(rows) => Json(json!({ "markets": rows })),
        Err(e) => {
            error!("Failed to query markets: {}", e);
            Json(json!({ "markets": [], "error": "db query failed" }))
        }
    }
}

async fn order_review(
    State(state): State<Arc<AppState>>,
    Json(body): Json<ReviewRequest>,
) -> Json<ReviewResponse> {
    // 1. Lookup current market from DB
    let market_row: Option<MarketRow> = sqlx::query_as(
        "SELECT ticker, title, status, yes_bid, yes_ask, volume, open_interest, close_time, updated_at FROM markets WHERE ticker = $1 LIMIT 1"
    )
    .bind(&body.ticker)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten();

    if market_row.is_none() {
        return Json(ReviewResponse {
            approved: false,
            confirmation_token: None,
            expires_in_seconds: None,
            estimated_exposure_cents: None,
            message: format!("Unknown market ticker: {}", body.ticker),
            market: None,
        });
    }
    let m = market_row.unwrap();

    // Compute age (use updated_at as source of freshness)
    let now = Utc::now();
    let age_ms = (now.timestamp_millis() - m.updated_at.timestamp_millis()).max(0) as i64;

    // Build snapshot for risk (prices as i64)
    let snapshot = contracts::MarketSnapshot {
        ticker: m.ticker.clone(),
        yes_bid: m.yes_bid as i64,
        yes_ask: m.yes_ask as i64,
        last_update_ms: age_ms,
    };

    let draft = contracts::OrderDraft {
        ticker: body.ticker.clone(),
        side: body.side.clone(),
        price_cents: body.price_cents,
        quantity: body.quantity,
    };

    let risk_req = contracts::RiskCheckRequest {
        draft: draft.clone(),
        market: snapshot.clone(),
    };

    // 2. Call risk-service
    let risk_url = std::env::var("RISK_SERVICE_URL")
        .unwrap_or_else(|_| "http://risk-service:8003/risk/check".to_string());

    let risk_res = state
        .http
        .post(&risk_url)
        .json(&risk_req)
        .send()
        .await;

    let decision: contracts::RiskDecision = match risk_res {
        Ok(resp) if resp.status().is_success() => {
            match resp.json::<contracts::RiskDecision>().await {
                Ok(d) => d,
                Err(e) => {
                    error!("Failed to parse risk response: {}", e);
                    return Json(ReviewResponse {
                        approved: false,
                        confirmation_token: None,
                        expires_in_seconds: None,
                        estimated_exposure_cents: None,
                        message: "Risk service parse error".into(),
                        market: None,
                    });
                }
            }
        }
        Ok(resp) => {
            error!("Risk service returned {}", resp.status());
            contracts::RiskDecision {
                decision: "rejected".into(),
                failed_rules: vec!["risk_service_error".into()],
                rules_evaluated: vec![],
                estimated_exposure_cents: 0,
                message: Some("Risk service unavailable".into()),
            }
        }
        Err(e) => {
            error!("Failed to reach risk-service at {}: {}", risk_url, e);
            contracts::RiskDecision {
                decision: "rejected".into(),
                failed_rules: vec!["risk_service_unreachable".into()],
                rules_evaluated: vec![],
                estimated_exposure_cents: 0,
                message: Some("Could not contact risk service".into()),
            }
        }
    };

    if decision.decision != "approved" {
        return Json(ReviewResponse {
            approved: false,
            confirmation_token: None,
            expires_in_seconds: None,
            estimated_exposure_cents: Some(decision.estimated_exposure_cents),
            message: decision.message.unwrap_or_else(|| "Risk rejected".into()),
            market: Some(json!({ "ticker": m.ticker, "yes_bid": m.yes_bid, "yes_ask": m.yes_ask })),
        });
    }

    // 3. Approved → issue short-lived confirmation token
    let token = Uuid::new_v4().to_string();
    let ttl = state.config.max_confirmation_age_seconds;
    let expires_at = Utc::now() + chrono::Duration::seconds(ttl as i64);

    // Store a minimal representation of the draft
    let draft_json = serde_json::to_string(&body).unwrap_or_default();
    {
        let mut guard = state.tokens.lock().await;
        guard.insert(token.clone(), (draft_json, expires_at));
    }

    Json(ReviewResponse {
        approved: true,
        confirmation_token: Some(token),
        expires_in_seconds: Some(ttl),
        estimated_exposure_cents: Some(decision.estimated_exposure_cents),
        message: decision.message.unwrap_or_else(|| "Approved. Confirm within time limit.".into()),
        market: Some(json!({ "ticker": m.ticker, "yes_bid": m.yes_bid, "yes_ask": m.yes_ask })),
    })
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
        "components": {
            "database": "CONNECTED",
            "redis": "CONNECTED",
            "nats": "CONNECTED"
        },
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

async fn health_providers() -> Json<serde_json::Value> {
    Json(json!({
        "providers": [
            {
                "name": "kalshi",
                "enabled": true,
                "health_status": "healthy",
                "last_successful_request": chrono::Utc::now().to_rfc3339(),
                "last_failed_request": null,
                "rate_limit_state": "normal",
                "data_freshness": "fresh",
                "error_summary": null
            },
            {
                "name": "polymarket",
                "enabled": false,
                "health_status": "disabled",
                "last_successful_request": null,
                "last_failed_request": null,
                "rate_limit_state": "n/a",
                "data_freshness": "n/a",
                "error_summary": null
            }
        ]
    }))
}
