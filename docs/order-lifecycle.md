# Order Lifecycle

This document describes the state machine and confirmation protocol that controls how orders are reviewed, checked for risk, authorized, and executed on the Kalshi exchange.

## 1. State Machine Diagram

```mermaid
stateDiagram-v2
    [*] --> draft : User inputs order details
    draft --> reviewed : API gateway validates details
    reviewed --> risk_checked : Deterministic risk service approves
    risk_checked --> user_confirmed : User inputs confirmation token
    user_confirmed --> submitted : Signed request sent to Kalshi
    submitted --> acknowledged : Exchange acknowledges receipt
    
    acknowledged --> filled : Complete match
    acknowledged --> partially_filled : Partial match
    acknowledged --> canceled : User cancels resting order
    
    reviewed --> rejected : Risk engine rejects
    user_confirmed --> rejected : Token expired or parameters changed
    acknowledged --> rejected : Exchange rejects (e.g. invalid price)
```

## 2. Phase Transitions & REST Orchestration

### Phase 1: Review & Risk Check (`POST /api/orders/review`)
1. Frontend posts order draft details (ticker, price, quantity, direction) to the API Gateway.
2. API Gateway requests validation from the Pre-Trade Risk Service (`risk-service`).
3. Risk Service evaluates limits (max contracts, exposure, spread).
4. If approved:
   - API Gateway generates a cryptographically random, short-lived **Confirmation Token** (saved in Redis with a 30-second TTL).
   - Returns token and estimated fees to frontend.
5. If rejected:
   - Returns a structured rejection response detailing failed risk check rules.

### Phase 2: User Confirmation (`POST /api/orders/submit`)
1. User reviews the edge calculation, fees, and risk status.
2. User clicks "Confirm Order".
3. Frontend posts confirmation token and target order details.
4. API Gateway:
   - Validates that the token exists and is not expired.
   - Validates that order details match the reviewed copy exactly.
   - Checks that market data has not gone stale.
5. If valid, forwards to the Execution Service (`execution-service`).
6. `execution-service` signs the request using volume-mounted secrets and submits to Kalshi's demo endpoint.
