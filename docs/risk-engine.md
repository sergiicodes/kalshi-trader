# Risk Engine Specifications

The risk service (`risk-service`) runs deterministic evaluations to prevent anomalous orders and protect capital.

## 1. Configurable Risk Limits

Risk limits are loaded at runtime from environment variables and can be dynamically checked. The core metrics include:

| Metric | Environment Variable | Default Value | Description |
|---|---|---|---|
| Max Contracts | `MAX_CONTRACTS_PER_ORDER` | 20 | Absolute limit on contract quantity in a single order |
| Max Order Loss | `MAX_LOSS_PER_ORDER_CENTS` | 1000 ($10.00) | Maximum loss potential on a single order |
| Max Daily Loss | `MAX_DAILY_LOSS_CENTS` | 5000 ($50.00) | Cumulative daily loss limit |
| Max Total Exposure | `MAX_TOTAL_OPEN_EXPOSURE_CENTS` | 10000 ($100.00) | Maximum absolute loss exposure across all open positions |
| Max Event Exposure | `MAX_EVENT_EXPOSURE_CENTS` | 2500 ($25.00) | Maximum exposure on a single Kalshi event |
| Max Category Exposure | `MAX_CATEGORY_EXPOSURE_CENTS` | 5000 ($50.00) | Maximum exposure within a single market category |
| Rate Limit | `MAX_ORDERS_PER_MINUTE` | 5 | Speed limit on submitted orders to prevent spamming |
| Max Spread | `MAX_SPREAD_CENTS` | 10 | Rejects orders if bid/ask spread is wider than this threshold |
| Data Freshness | `MAX_MARKET_DATA_AGE_MS` | 5000 | Rejects orders if the matching market data is older than this |

## 2. Decision Event Format

Every request evaluated produces an auditable `risk.decision` record published to NATS and persisted in Postgres:

```json
{
  "decision": "approved", // "approved" or "rejected"
  "rules_evaluated": [
    "max_contracts_per_order",
    "max_loss_per_order",
    "max_daily_loss"
  ],
  "failed_rules": [],
  "calculated_exposure": {
    "current_total_exposure_cents": 1200,
    "projected_total_exposure_cents": 1800
  },
  "market_data_age_ms": 120,
  "decision_time": "2026-07-03T20:00:00.000Z",
  "risk_version": "1.0.0"
}
```

## 3. Global Kill Switch

A global kill switch is maintained in Redis:
* **Triggering**: A user command on the UI or an automated rate-limit alert can activate the kill switch.
* **State Behavior**:
  * All incoming new orders are immediately rejected by `risk-service`.
  * Resting order cancellations are permitted.
  * Live market ingestion continues to allow book recovery.
  * A persistent red warning banner is visible on the UI.
  * A system audit event is written.
