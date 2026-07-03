-- Enable TimescaleDB extension if available (will be handled by timescale image)
CREATE EXTENSION IF NOT EXISTS timescaledb;

-- Identity and settings
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS provider_configs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    provider_name VARCHAR(50) UNIQUE NOT NULL,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    api_key_vault_path VARCHAR(255),
    settings JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS provider_health (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    provider_name VARCHAR(50) UNIQUE NOT NULL,
    health_status VARCHAR(50) NOT NULL,
    last_successful_request TIMESTAMPTZ,
    last_failed_request TIMESTAMPTZ,
    rate_limit_state JSONB NOT NULL DEFAULT '{}'::jsonb,
    data_freshness VARCHAR(50) NOT NULL,
    error_summary TEXT,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Kalshi entities
CREATE TABLE IF NOT EXISTS events (
    event_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    external_id VARCHAR(255) UNIQUE NOT NULL,
    title TEXT NOT NULL,
    description TEXT,
    category VARCHAR(255),
    status VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS markets (
    market_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    event_id UUID REFERENCES events(event_id) ON DELETE CASCADE,
    ticker VARCHAR(255) UNIQUE NOT NULL,
    title TEXT NOT NULL,
    status VARCHAR(50) NOT NULL,
    yes_bid INT NOT NULL DEFAULT 0, -- price in cents
    yes_ask INT NOT NULL DEFAULT 0,
    volume BIGINT NOT NULL DEFAULT 0,
    open_interest BIGINT NOT NULL DEFAULT 0,
    close_time TIMESTAMPTZ NOT NULL,
    settle_time TIMESTAMPTZ,
    rules TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Operations and audit logs
CREATE TABLE IF NOT EXISTS audit_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    event_type VARCHAR(100) NOT NULL,
    actor VARCHAR(255) NOT NULL,
    details JSONB NOT NULL DEFAULT '{}'::jsonb,
    correlation_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Time-series data: market snapshots (to be transformed to Timescale hypertables in deployment)
CREATE TABLE IF NOT EXISTS market_snapshots (
    time TIMESTAMPTZ NOT NULL,
    market_id UUID NOT NULL,
    yes_bid INT NOT NULL,
    yes_ask INT NOT NULL,
    volume BIGINT NOT NULL,
    open_interest BIGINT NOT NULL,
    PRIMARY KEY (time, market_id)
);

-- Attempt hypertable conversion (ignores failure if Timescale is not loaded)
SELECT create_hypertable('market_snapshots', 'time', if_not_exists => TRUE);
