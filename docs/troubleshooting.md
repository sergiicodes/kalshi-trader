# Troubleshooting Guide

This document lists operational failure states and the step-by-step procedures to debug and resolve them.

## 1. WebSocket Gaps and Disconnection

If the connection to the Kalshi exchange drops:
* **Symptom**: Logs from `market-gateway` report `WebSocket closed` or `Heartbeat missed`.
* **Auto-Recovery**: `market-gateway` will attempt reconnection automatically using exponential backoff.
* **Sequence Gap Detection**:
  * Every market delta message contains a sequence number.
  * If a sequence gap is detected (e.g. message sequence jumps from `N` to `N+2`), `market-gateway` triggers a book resynchronization.
  * During resynchronization, it fetches a fresh order book snapshot from the Kalshi REST API, discards intermediate state, and applies subsequent deltas.
* **Manual Intervention**:
  * Restart the ingestion container:
    ```bash
    docker compose restart market-gateway
    ```

---

## 2. Risk Engine Rejections

If orders are blocked by the risk service:
* **Symptom**: Rejections with `failed_rules` in logs or frontend alert banner.
* **Resolution**:
  1. Check data freshness in the logs. If market data age exceeds `MAX_MARKET_DATA_AGE_MS` (5000ms), wait for new ticks or check internet connection.
  2. Verify portfolio exposure and open positions. If exposure bounds are met, reduce draft order quantity.
  3. Check the global kill switch status on the system health page. If active, resolve the underlying operational issue and disable the kill switch.

---

## 3. Database & NATS Lag

If real-time updates are slow or NATS queues are backing up:
* **Symptom**: Consumer lag metrics on `/health/ready` or system metrics exceed thresholds.
* **Diagnostics**:
  1. Run `docker compose ps` to verify all containers are healthy.
  2. Check Redis memory usage and NATS stream consumer metrics.
  3. To reset NATS JetStream and databases completely to a clean state:
     ```bash
     make reset-local
     ```
