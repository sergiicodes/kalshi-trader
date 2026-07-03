# Personal Kalshi Research and Execution Terminal

This repository contains a production-minded MVP for a personal event-trading workstation, designed as a Bloomberg-style terminal for Kalshi markets. It integrates live prediction-market data, external evidence, probability estimates, portfolio risk, research notes, alerts, paper trading, and tightly controlled order execution.

---

## 1. Safety Architecture (Non-Negotiable)

* **Demo Environment Only**: Trading is restricted to the Kalshi Demo environment. Live production trading is hard-blocked at startup if `KALSHI_MODE=production`.
* **Human Confirmation**: Every order must be explicitly reviewed and confirmed by the user. No autonomous trading is allowed. Order execution uses short-lived confirmation tokens.
* **Deterministic Risk Engine**: The risk service enforces hard risk limits (e.g., maximum exposure, spread boundaries, stale data checks) deterministically on the backend.
* **Separation of LLM**: LLM is limited to summarizing research and text evidence. It has **no** access to order placement, risk controls, or balance calculations.

---

## 2. Directory Structure

```text
personal-event-terminal/
├── apps/
│   └── web/                   # Next.js Frontend
├── services/
│   ├── api-gateway/           # Axum API Gateway (Rust)
│   ├── market-gateway/        # Kalshi WS/REST Ingestion (Rust)
│   ├── execution-service/     # Order submission & signing (Rust)
│   ├── risk-service/          # Portfolio & Pre-trade Risk (Rust)
│   └── analytics-worker/      # Python research & analytics
├── packages/
│   ├── contracts/             # Shared Event Contracts (Rust)
│   └── config/                # Common Configuration Parser (Rust)
├── migrations/                # Database Migrations (SQLx)
├── infrastructure/            # Docker & NATS Configurations
├── Makefile                   # Project commands
└── README.md                  # Main entrypoint
```

---

## 3. Quick Start

### Prerequisites
* Docker & Docker Compose
* Node.js & npm (optional, for local frontend run)
* Python 3.12+ (optional, for local analytics run)

### Setup & Run
1. Copy configuration template and edit if needed:
   ```bash
   cp .env.example .env
   ```
2. Start the entire stack in Docker Compose:
   ```bash
   docker compose up --build
   ```
3. Access the terminal:
   * Frontend: `http://localhost:3000`
   * API Gateway Health: `http://localhost:8000/health/live`

### Makefile CLI
* `make up` - Spin up Docker containers
* `make down` - Tear down Docker containers
* `make test-rust` - Run Rust tests inside workspace
* `make generate-contracts` - Dump JSON schema definitions
