# Canonical Event Contracts

All messages published to NATS streams or exchanged between microservices must adhere to structured schemas. 

## 1. Canonical Event Header

Every message has the following envelope structure:

```json
{
  "event_id": "uuid",
  "event_type": "provider.entity.action.v1",
  "schema_version": 1,
  "source": "kalshi",
  "source_event_id": "external-id",
  "source_time": "2026-07-02T18:00:00.000Z",
  "ingestion_time": "2026-07-02T18:00:00.120Z",
  "processing_time": "2026-07-02T18:00:00.145Z",
  "correlation_id": "uuid",
  "payload": {}
}
```

## 2. Event Types & NATS Subjects

The following stream mapping is enforced:

| NATS Subject | Event Type | Description |
|---|---|---|
| `market.kalshi.market` | `kalshi.market.discovered.v1` | Published when a new market is scanned or parsed |
| `market.kalshi.market` | `kalshi.market.updated.v1` | Real-time price/spread/status updates |
| `market.kalshi.orderbook` | `kalshi.orderbook.snapshot.v1` | Full order book snapshot serialization |
| `market.kalshi.orderbook` | `kalshi.orderbook.delta.v1` | Depth levels change deltas |
| `market.kalshi.trade` | `kalshi.trade.received.v1` | Public transaction execution event |
| `execution.order` | `kalshi.order.submitted.v1` | Draft confirmed by user and signed |
| `execution.order` | `kalshi.order.acknowledged.v1` | Acknowledged by Kalshi exchange |
| `execution.order` | `kalshi.order.rejected.v1` | Rejected by Exchange or Exec service |
| `execution.order` | `kalshi.order.canceled.v1` | Request to cancel resting order |
| `execution.fill` | `kalshi.fill.received.v1` | Partial/complete transaction fills |
| `risk.decision` | `risk.decision.created.v1` | Log of evaluated pre-trade risk checks |
| `system.audit` | `audit.event.created.v1` | Critical actions (login, kill switch, override) |

## 3. Schema Schema validation

Schemas are maintained inside `packages/contracts/src/lib.rs` and compiled into JSON definitions within the `schemas/` directory using the `make generate-contracts` target. Servicing bounds check incoming payloads against these JSON schemas to ensure compatibility.
