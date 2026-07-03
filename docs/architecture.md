# Architecture Documentation

The Personal Kalshi Research and Execution Terminal is a distributed system consisting of decoupled microservices designed to run locally via Docker Compose.

## System Topology

```mermaid
graph TD
    UI[apps/web] -->|HTTP/WebSockets| API[api-gateway]
    API -->|REST| Risk[risk-service]
    API -->|REST| Exec[execution-service]

    Market[market-gateway] -->|Publish| NATS[NATS JetStream]
    Exec -->|Publish| NATS
    Analytics[analytics-worker] -->|Publish| NATS

    NATS -->|Subscribe| API
    NATS -->|Subscribe| Risk
    NATS -->|Subscribe| Analytics

    API --> Postgres[(Postgres/TimescaleDB)]
    Market --> Postgres
    Exec --> Postgres
    Risk --> Postgres

    API --> Redis[(Redis Cache)]
    Market --> Redis
    Exec --> Redis
    Risk --> Redis
```

## Services

### 1. Web Frontend (`apps/web`)
* **Tech Stack**: React, Next.js (App Router), TypeScript, Tailwind CSS, TanStack Query, Zustand, Apache ECharts.
* **Role**: Visual terminal for scanning markets, reading research logs, drafting orders, and confirming executions.

### 2. API Gateway (`services/api-gateway`)
* **Tech Stack**: Rust, Axum, SQLx, Redis.
* **Role**: Exposes REST interfaces to the frontend, manages WebSocket connections for real-time order-book updates, runs authentication, and orchestrates the multi-stage human confirmation workflow for order submission.

### 3. Market Ingestion Gateway (`services/market-gateway`)
* **Tech Stack**: Rust, Tokio-Tungstenite, NATS.
* **Role**: Ingests websocket feeds from Kalshi, manages real-time order books in memory, publishes canonical market data events, and records raw snapshots/deltas for historical replay.

### 4. Execution Service (`services/execution-service`)
* **Tech Stack**: Rust, Reqwest, cryptography.
* **Role**: Only service authorized to sign Kalshi requests with the API key/private key. Handles demo executions, order status queries, and fill callbacks.

### 5. Pre-Trade Risk Service (`services/risk-service`)
* **Tech Stack**: Rust, deterministic integer arithmetic.
* **Role**: Performs pre-flight checks on order draft sizing, overall portfolio exposure limit checks, and checks for stale data or abnormal spreads. Exposes a global kill-switch.

### 6. Analytics Worker (`services/analytics-worker`)
* **Tech Stack**: Python 3.12, FastAPI, Polars, DuckDB, Pydantic.
* **Role**: Ingests external datasets (Reddit, news, FRED observations) and calculates pre-computed signal values.
