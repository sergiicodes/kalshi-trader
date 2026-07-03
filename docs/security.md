# Security Architecture

This document details the security constraints enforced by the terminal to guarantee safe research and trading.

## 1. Production Hard-Block

To prevent accidental live capital loss, production execution is entirely disabled in the codebase:
- The system configuration restricts execution to `research`, `paper`, and `demo` modes.
- If `KALSHI_MODE` is set to `production` in `.env`, the `config` module immediately returns an error.
- All microservices check this condition on start and will fail to boot if production is enabled.

## 2. Human Confirmation Protocol

The backend guarantees that no orders are placed automatically. Every order follows this strict state pipeline:
1. **Draft**: User drafts an order on the UI.
2. **Review**: The system checks credentials and parameters.
3. **Risk Checked**: Pre-trade limits are validated by `risk-service`.
4. **User Confirmed**: The user explicitly clicks "Confirm" on the UI within a short time window.
5. **Submitted**: The execution service signs and submits the order to Kalshi.

### Short-lived Tokens
* When an order is reviewed and risk checked, the API Gateway generates a cryptographically secure, short-lived confirmation token.
* This token is saved in Redis with an expiration of `MAX_CONFIRMATION_AGE_SECONDS` (default: 30 seconds).
* The user's final confirm request must contain this token. If it is expired, missing, or any details of the order changed since the review, the submission is rejected.

## 3. Secret Management
* **Exchanges Secrets**: Private keys and API keys must never be returned to the browser or stored in the database.
* **Volume Mounted Secrets**: The Kalshi private key is mounted into the `execution-service` container as a read-only Docker secret/file (`/run/secrets/kalshi_private_key.pem`).
* **Logs Sanitization**: Logging frameworks are configured to filter and sanitize any occurrences of keys or headers containing credential signatures.
