use contracts::{
    AuditEventPayload, CanonicalEvent, HealthStatusPayload, KalshiMarketDiscoveredPayload,
    KalshiMarketUpdatedPayload,
};
use schemars::schema_for;
use std::fs::{create_dir_all, write};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = Path::new("schemas");
    create_dir_all(out_dir)?;

    // 1. Health Event Schema
    let health_schema = schema_for!(CanonicalEvent<HealthStatusPayload>);
    write(
        out_dir.join("health_status_event.json"),
        serde_json::to_string_pretty(&health_schema)?,
    )?;

    // 2. Kalshi Market Discovered
    let market_disc_schema = schema_for!(CanonicalEvent<KalshiMarketDiscoveredPayload>);
    write(
        out_dir.join("kalshi_market_discovered_event.json"),
        serde_json::to_string_pretty(&market_disc_schema)?,
    )?;

    // 3. Kalshi Market Updated
    let market_up_schema = schema_for!(CanonicalEvent<KalshiMarketUpdatedPayload>);
    write(
        out_dir.join("kalshi_market_updated_event.json"),
        serde_json::to_string_pretty(&market_up_schema)?,
    )?;

    // 4. Audit Event
    let audit_schema = schema_for!(CanonicalEvent<AuditEventPayload>);
    write(
        out_dir.join("audit_event.json"),
        serde_json::to_string_pretty(&audit_schema)?,
    )?;

    println!("Schemas generated successfully in 'schemas/' directory.");
    Ok(())
}
