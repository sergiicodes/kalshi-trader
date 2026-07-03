# Local Development Guide

Follow this guide to run, debug, and test the Personal Kalshi Research and Execution Terminal.

## 1. Prerequisites

Verify that the following tools are installed locally:
- **Docker & Docker Compose** (minimum Docker v24+, Compose v2.20+)
- **Python 3.12+** (optional, for local python tests and ruff linting)
- **Node.js v20+** (optional, for running Vitest/ESLint locally)

## 2. Initial Setup

1. Clone the repository.
2. Initialize the environment configuration:
   ```bash
   cp .env.example .env
   ```
3. Boot the environment database, redis, and NATS services:
   ```bash
   make reset-local
   ```
4. Build and start the service containers:
   ```bash
   make up
   ```

The terminal interface will be accessible at `http://localhost:3000`.

## 3. Running Verification and Tests

### Rust Microservices
Because Cargo is not required on the host system, we run Cargo operations inside the containers or build images. To verify code style and tests:
- **Test Suite**: Run `make test-rust` (which will boot containers and trigger internal test suites).
- **Lint Check**: Run `make lint` to check clippy rules.

### Python Analytics Worker
To execute tests for signals and data loaders:
1. Create a virtual environment:
   ```bash
   cd services/analytics-worker
   python -m venv .venv
   .venv/bin/pip install -e .
   ```
2. Run tests:
   ```bash
   pytest
   ```

### Web Frontend
To run React/Next.js tests and lint checks:
```bash
cd apps/web
npm install
npm run test
npm run lint
```
