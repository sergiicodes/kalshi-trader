# Provider Integrations

This document tracks the integration status, rate limits, and failure characteristics of external APIs.

## 1. Provider Status Parameters

Every adapter reports health and metadata matching the canonical structure:
- **Provider Name**: e.g., `kalshi`, `reddit`, `fred`.
- **Health Status**: `healthy`, `degraded`, `failed`, or `disabled`.
- **Last Successful Request**: Timestamp.
- **Last Failed Request**: Timestamp.
- **Rate-limit State**: Percentage utilization or tokens remaining.
- **Data Freshness**: Latency gap from observation time.
- **Error Summary**: Description of the last error code/response.

---

## 2. Ingestion Matrix

| Provider | Enabled (MVP) | Ingestion Path | Strategy on Failure |
|---|---|---|---|
| **Kalshi REST** | Yes | Direct HTTP via `market-gateway` | Retry with exponential backoff; fallback to cached DB data |
| **Kalshi WS** | Yes | WebSocket connection | Auto-reconnect; gap detection & request snapshot |
| **Polymarket** | Yes | Public REST API | Degrade gracefully; hide comparative graphs |
| **Reddit** | Yes | PRAW OAuth Client / REST | Disable Reddit signals; alert user |
| **FRED** | Yes | St. Louis Fed REST API | Cache values; disable live economic update alerts |
| **BLS** | Yes | US Bureau of Labor REST API | Cache values; disable live economic update alerts |
| **GDELT** | Yes | GDELT Web Ingest | Disable news feed; preserve existing logs |
| **Coinbase WS** | Optional | WS stream (stubbed) | Silently ignore |
| **LLM Provider** | Optional | API integration (stubbed) | Disable narrative summary; show raw documents |
| **Discord Alerts**| Optional | Webhook | Log locally, ignore failures |
