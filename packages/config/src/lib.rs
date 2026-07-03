use serde::{Deserialize, Serialize};
use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KalshiMode {
    Research,
    Paper,
    Demo,
    Production,
}

impl std::fmt::Display for KalshiMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Research => write!(f, "research"),
            Self::Paper => write!(f, "paper"),
            Self::Demo => write!(f, "demo"),
            Self::Production => write!(f, "production"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub app_env: String,
    pub app_mode: String,
    pub database_url: String,
    pub redis_url: String,
    pub nats_url: String,
    pub kalshi_mode: KalshiMode,
    pub kalshi_base_url: String,
    pub kalshi_ws_url: String,
    pub kalshi_api_key_id: String,
    pub kalshi_private_key_path: PathBuf,

    // Risk Limits
    pub max_contracts_per_order: u64,
    pub max_loss_per_order_cents: u64,
    pub max_daily_loss_cents: u64,
    pub max_total_open_exposure_cents: u64,
    pub max_event_exposure_cents: u64,
    pub max_category_exposure_cents: u64,
    pub max_orders_per_minute: u64,
    pub max_spread_cents: u64,
    pub max_market_data_age_ms: u64,
    pub max_confirmation_age_seconds: u64,
}

impl AppConfig {
    pub fn load() -> Result<Self, String> {
        // Attempt to load .env file if it exists, ignore error if missing (e.g. inside Docker)
        let _ = dotenvy::dotenv();

        let kalshi_mode_str = env::var("KALSHI_MODE").unwrap_or_else(|_| "research".to_string());
        let kalshi_mode = match kalshi_mode_str.to_lowercase().as_str() {
            "research" => KalshiMode::Research,
            "paper" => KalshiMode::Paper,
            "demo" => KalshiMode::Demo,
            "production" => {
                return Err("CRITICAL ERROR: KALSHI_MODE=production is intentionally disabled in the MVP to prevent accidental live risk. System will refuse to boot.".to_string());
            }
            _ => return Err(format!("Unknown KALSHI_MODE: {}", kalshi_mode_str)),
        };

        let config = AppConfig {
            app_env: env::var("APP_ENV").unwrap_or_else(|_| "development".to_string()),
            app_mode: env::var("APP_MODE").unwrap_or_else(|_| "fixture".to_string()),
            database_url: env::var("DATABASE_URL").unwrap_or_else(|_| {
                "postgres://terminal:terminal@localhost:5432/terminal".to_string()
            }),
            redis_url: env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            nats_url: env::var("NATS_URL").unwrap_or_else(|_| "nats://localhost:4222".to_string()),
            kalshi_mode,
            kalshi_base_url: env::var("KALSHI_BASE_URL").unwrap_or_default(),
            kalshi_ws_url: env::var("KALSHI_WS_URL").unwrap_or_default(),
            kalshi_api_key_id: env::var("KALSHI_API_KEY_ID").unwrap_or_default(),
            kalshi_private_key_path: PathBuf::from(
                env::var("KALSHI_PRIVATE_KEY_PATH").unwrap_or_default(),
            ),

            // Risk parsing with safe fallbacks
            max_contracts_per_order: parse_env_u64("MAX_CONTRACTS_PER_ORDER", 20),
            max_loss_per_order_cents: parse_env_u64("MAX_LOSS_PER_ORDER_CENTS", 1000),
            max_daily_loss_cents: parse_env_u64("MAX_DAILY_LOSS_CENTS", 5000),
            max_total_open_exposure_cents: parse_env_u64("MAX_TOTAL_OPEN_EXPOSURE_CENTS", 10000),
            max_event_exposure_cents: parse_env_u64("MAX_EVENT_EXPOSURE_CENTS", 2500),
            max_category_exposure_cents: parse_env_u64("MAX_CATEGORY_EXPOSURE_CENTS", 5000),
            max_orders_per_minute: parse_env_u64("MAX_ORDERS_PER_MINUTE", 5),
            max_spread_cents: parse_env_u64("MAX_SPREAD_CENTS", 10),
            max_market_data_age_ms: parse_env_u64("MAX_MARKET_DATA_AGE_MS", 5000),
            max_confirmation_age_seconds: parse_env_u64("MAX_CONFIRMATION_AGE_SECONDS", 30),
        };

        Ok(config)
    }
}

fn parse_env_u64(key: &str, default: u64) -> u64 {
    env::var(key)
        .ok()
        .and_then(|val| val.parse::<u64>().ok())
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, OnceLock};

    static ENV_MUTEX: OnceLock<Mutex<()>> = OnceLock::new();

    fn lock_env() -> std::sync::MutexGuard<'static, ()> {
        ENV_MUTEX.get_or_init(|| Mutex::new(())).lock().unwrap()
    }

    #[test]
    fn test_production_mode_disabled() {
        let _guard = lock_env();
        std::env::set_var("KALSHI_MODE", "production");
        let result = AppConfig::load();
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("intentionally disabled"));
        std::env::remove_var("KALSHI_MODE");
    }

    #[test]
    fn test_fallback_config() {
        let _guard = lock_env();
        std::env::set_var("KALSHI_MODE", "demo");
        let result = AppConfig::load();
        assert!(result.is_ok());
        let config = result.unwrap();
        assert_eq!(config.kalshi_mode, KalshiMode::Demo);
        std::env::remove_var("KALSHI_MODE");
    }
}
