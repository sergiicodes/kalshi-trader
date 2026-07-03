use axum::{routing::get, Json, Router};
use chrono::{DateTime, Utc};
use config::{AppConfig, KalshiMode};
use contracts::{CanonicalEvent, KalshiMarketUpdatedPayload};
use serde::Deserialize;
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use std::collections::HashSet;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::time;
use tracing::{error, info, warn};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
struct KalshiMarketsResp {
    markets: Vec<KalshiMarketRaw>,
}

#[derive(Debug, Deserialize)]
struct KalshiMarketRaw {
    ticker: String,
    title: Option<String>,
    yes_bid_dollars: Option<String>,
    yes_ask_dollars: Option<String>,
    volume_fp: Option<String>,
    open_interest_fp: Option<String>,
    status: Option<String>,
    close_time: Option<String>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    info!("Starting market-gateway...");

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

    // Connect to Postgres
    let db_pool = match PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
    {
        Ok(pool) => {
            info!("Connected to database");
            pool
        }
        Err(e) => {
            error!("Failed to connect to database: {}", e);
            std::process::exit(1);
        }
    };

    // Connect to NATS
    let nats_client = match async_nats::connect(&config.nats_url).await {
        Ok(client) => {
            info!("Connected to NATS at {}", config.nats_url);
            client
        }
        Err(e) => {
            error!("Failed to connect to NATS: {}", e);
            std::process::exit(1);
        }
    };

    // Determine Kalshi base URL (safe defaults for demo/research)
    let kalshi_base = resolve_kalshi_base(&config);
    info!("Using Kalshi base URL: {}", kalshi_base);

    // Spawn the ingestion loop
    let db_for_ingest = db_pool.clone();
    let nats_for_ingest = nats_client.clone();
    let base_for_ingest = kalshi_base.clone();
    tokio::spawn(async move {
        run_ingestion_loop(db_for_ingest, nats_for_ingest, base_for_ingest).await;
    });

    // HTTP server (health only for now)
    let app = Router::new()
        .route("/health/live", get(health_live))
        .route("/health/ready", get(health_ready));

    let port = std::env::var("PORT").unwrap_or_else(|_| "8001".to_string());
    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();
    info!("Listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

fn resolve_kalshi_base(config: &AppConfig) -> String {
    if !config.kalshi_base_url.is_empty() {
        return config.kalshi_base_url.clone();
    }
    match config.kalshi_mode {
        KalshiMode::Production => "https://external-api.kalshi.com/trade-api/v2".to_string(),
        _ => "https://external-api.demo.kalshi.co/trade-api/v2".to_string(),
    }
}

async fn run_ingestion_loop(
    pool: sqlx::PgPool,
    nats: async_nats::Client,
    base_url: String,
) {
    let mut interval = time::interval(Duration::from_secs(10));
    let mut seen_tickers: HashSet<String> = HashSet::new();
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .expect("failed to build http client");

    loop {
        interval.tick().await;

        match fetch_markets(&http, &base_url).await {
            Ok(resp) => {
                info!("Fetched {} markets", resp.markets.len());

                for raw in resp.markets {
                    let yes_bid = parse_dollars_to_cents(&raw.yes_bid_dollars);
                    let yes_ask = parse_dollars_to_cents(&raw.yes_ask_dollars);
                    let volume = parse_float_to_i64(&raw.volume_fp);
                    let open_interest = parse_float_to_i64(&raw.open_interest_fp);
                    let status = raw.status.clone().unwrap_or_else(|| "unknown".to_string());
                    let title = raw.title.clone().unwrap_or_else(|| raw.ticker.clone());
                    let close_time_db = raw
                        .close_time
                        .as_deref()
                        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|| Utc::now() + chrono::Duration::days(365));

                    let close_time_payload: Option<DateTime<Utc>> = raw
                        .close_time
                        .as_deref()
                        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                        .map(|dt| dt.with_timezone(&Utc));

                    // Upsert market and get market_id reliably
                    let market_id: Result<uuid::Uuid, _> = sqlx::query_scalar::<_, uuid::Uuid>(
                        r#"
                        INSERT INTO markets (ticker, title, status, yes_bid, yes_ask, volume, open_interest, close_time, rules, updated_at)
                        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NOW())
                        ON CONFLICT (ticker) DO UPDATE SET
                            title = EXCLUDED.title,
                            status = EXCLUDED.status,
                            yes_bid = EXCLUDED.yes_bid,
                            yes_ask = EXCLUDED.yes_ask,
                            volume = EXCLUDED.volume,
                            open_interest = EXCLUDED.open_interest,
                            close_time = EXCLUDED.close_time,
                            updated_at = NOW()
                        RETURNING market_id
                        "#,
                    )
                    .bind(&raw.ticker)
                    .bind(&title)
                    .bind(&status)
                    .bind(yes_bid)
                    .bind(yes_ask)
                    .bind(volume)
                    .bind(open_interest)
                    .bind(close_time_db)
                    .bind("") // rules - can be enriched later
                    .fetch_one(&pool)
                    .await;

                    let market_id = match market_id {
                        Ok(id) => id,
                        Err(e) => {
                            warn!("Failed to upsert market {}: {}", raw.ticker, e);
                            continue;
                        }
                    };

                    // Insert snapshot directly with known id
                    if let Err(e) = sqlx::query(
                        r#"
                        INSERT INTO market_snapshots (time, market_id, yes_bid, yes_ask, volume, open_interest)
                        VALUES (NOW(), $1, $2, $3, $4, $5)
                        "#,
                    )
                    .bind(market_id)
                    .bind(yes_bid)
                    .bind(yes_ask)
                    .bind(volume)
                    .bind(open_interest)
                    .execute(&pool)
                    .await
                    {
                        warn!("Failed to insert snapshot for {}: {}", raw.ticker, e);
                    }

                    // Publish canonical updated event
                    let payload = KalshiMarketUpdatedPayload {
                        market_ticker: raw.ticker.clone(),
                        title,
                        yes_bid,
                        yes_ask,
                        volume,
                        open_interest,
                        status,
                        close_time: close_time_payload,
                    };

                    let event = CanonicalEvent {
                        event_id: Uuid::new_v4(),
                        event_type: "kalshi.market.updated.v1".to_string(),
                        schema_version: 1,
                        source: "kalshi".to_string(),
                        source_event_id: Some(raw.ticker.clone()),
                        source_time: Utc::now(),
                        ingestion_time: Utc::now(),
                        processing_time: Utc::now(),
                        correlation_id: Uuid::new_v4(),
                        payload,
                    };

                    let subject = "market.kalshi.market";
                    if let Ok(json) = serde_json::to_vec(&event) {
                        if let Err(e) = nats.publish(subject, bytes::Bytes::from(json)).await {
                            warn!("Failed to publish to NATS: {}", e);
                        } else if seen_tickers.len() % 25 == 0 {
                            info!("Published market update event for {}", raw.ticker);
                        }
                    }

                    // Optionally publish discovered the first time we see a ticker
                    if seen_tickers.insert(raw.ticker.clone()) {
                        // For now we skip a separate discovered publish to keep scope small.
                        // A future enhancement can publish KalshiMarketDiscoveredPayload here.
                    }
                }
            }
            Err(e) => {
                warn!("Failed to fetch markets: {}", e);
            }
        }
    }
}

async fn fetch_markets(
    client: &reqwest::Client,
    base: &str,
) -> Result<KalshiMarketsResp, reqwest::Error> {
    let url = format!("{}/markets?limit=200&status=open", base.trim_end_matches('/'));
    client
        .get(&url)
        .send()
        .await?
        .json::<KalshiMarketsResp>()
        .await
}

fn parse_dollars_to_cents(opt: &Option<String>) -> i64 {
    opt.as_deref()
        .and_then(|s| s.parse::<f64>().ok())
        .map(|f| (f * 100.0).round() as i64)
        .unwrap_or(0)
}

fn parse_float_to_i64(opt: &Option<String>) -> i64 {
    opt.as_deref()
        .and_then(|s| s.parse::<f64>().ok())
        .map(|f| f.round() as i64)
        .unwrap_or(0)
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
