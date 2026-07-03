# Architectural Decision Record: Key System Design Decisions

This document records the design decisions made for the MVP of the Personal Kalshi Research and Execution Terminal.

---

## 1. Rust for Core Services
* **Decision**: Implement `api-gateway`, `market-gateway`, `execution-service`, and `risk-service` in Rust.
* **Rationale**: High concurrency, type safety, low CPU/memory overhead, and excellent performance characteristics under load. This guarantees fast order-book reconstructs and zero garbage collection pauses.

## 2. Python for Analytics Worker
* **Decision**: Implement `analytics-worker` in Python 3.12+.
* **Rationale**: Python is the industry standard for scientific research, offering robust libraries like Polars, Pydantic, HTTPX, and DuckDB. This keeps complex numerical data processing isolated from core trading execution.

## 3. PostgreSQL and TimescaleDB
* **Decision**: Use PostgreSQL with the TimescaleDB extension as the main persistence layer.
* **Rationale**: Provides SQL indexing for structure data (users, configurations, theses) alongside efficient time-series optimization for market snapshots and trades.

## 4. NATS JetStream
* **Decision**: Use NATS JetStream as the event broker.
* **Rationale**: NATS is a lightweight, high-performance messaging system supporting pub/sub streams, durable subscriptions, gap replays, and explicit ACKs.

## 5. Human-Confirmed Execution
* **Decision**: Strictly require manual human review and confirmation token for all trading submissions.
* **Rationale**: Ensures the workstation acts purely as an assistive execution terminal rather than an autonomous bot. This mitigates capital risk.

## 6. Exact Arithmetic
* **Decision**: Store all financial variables (prices, balances, contracts) as exact integer cents or fixed-point values.
* **Rationale**: Binary floating-point representation causes rounding errors that are unacceptable in financial systems.

## 7. Provider Adapters and Feature Flags
* **Decision**: Wrap third-party services behind interfaces and feature flags.
* **Rationale**: Keeps services functional when non-essential providers (e.g., Polymarket, news APIs) are unavailable or rate-limited.

## 8. Raw-Event Preservation
* **Decision**: Store raw incoming provider payloads alongside normalized relational records.
* **Rationale**: Allows backtesting, gap replay, and validation of parsing logic changes without losing raw historical details.

## 9. Production Trading Disabled
* **Decision**: Explicitly check and crash on startup if `KALSHI_MODE=production`.
* **Rationale**: Protects against user error and code bugs submitting trades to live markets during early stage workstation validation.
