use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct CanonicalEvent<T> {
    pub event_id: Uuid,
    pub event_type: String, // e.g. "kalshi.market.discovered.v1"
    pub schema_version: u32,
    pub source: String,
    pub source_event_id: Option<String>,
    pub source_time: DateTime<Utc>,
    pub ingestion_time: DateTime<Utc>,
    pub processing_time: DateTime<Utc>,
    pub correlation_id: Uuid,
    pub payload: T,
}

// Concrete Payloads for Phase 0 and Phase 1
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct HealthStatusPayload {
    pub service_name: String,
    pub status: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KalshiMarketDiscoveredPayload {
    pub market_ticker: String,
    pub title: String,
    pub category: String,
    pub rules: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct KalshiMarketUpdatedPayload {
    pub market_ticker: String,
    pub title: String,
    pub yes_bid: i64,
    pub yes_ask: i64,
    pub volume: i64,
    pub open_interest: i64,
    pub status: String,
    pub close_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct AuditEventPayload {
    pub action: String,
    pub actor: String,
    pub details: String,
}

// --- Slice 2: Risk & Order Review contracts ---
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct OrderDraft {
    pub ticker: String,
    pub side: String, // "yes" or "no"
    pub price_cents: i64,
    pub quantity: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct MarketSnapshot {
    pub ticker: String,
    pub yes_bid: i64,
    pub yes_ask: i64,
    pub last_update_ms: i64, // age or timestamp millis for freshness
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RiskCheckRequest {
    pub draft: OrderDraft,
    pub market: MarketSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct RiskDecision {
    pub decision: String, // "approved" | "rejected"
    pub failed_rules: Vec<String>,
    pub rules_evaluated: Vec<String>,
    pub estimated_exposure_cents: i64,
    pub message: Option<String>,
}
