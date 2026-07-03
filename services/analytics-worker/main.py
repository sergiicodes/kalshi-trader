import os
import uvicorn
from fastapi import FastAPI
from datetime import datetime

import sentry_sdk
from sentry_sdk.integrations.fastapi import FastApiIntegration

sentry_dsn = os.getenv("SENTRY_DSN")
if sentry_dsn:
    sentry_sdk.init(
        dsn=sentry_dsn,
        integrations=[FastApiIntegration()],
        traces_sample_rate=0.1,
        environment=os.getenv("APP_ENV", "development"),
    )

app = FastAPI(title="analytics-worker")

@app.get("/health/live")
def health_live():
    return {
        "status": "UP",
        "timestamp": datetime.utcnow().isoformat() + "Z"
    }

@app.get("/health/ready")
def health_ready():
    return {
        "status": "READY",
        "timestamp": datetime.utcnow().isoformat() + "Z"
    }

if __name__ == "__main__":
    port = int(os.getenv("PORT", "8004"))
    uvicorn.run(app, host="0.0.0.0", port=port)
