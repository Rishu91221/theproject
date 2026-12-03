use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub env_name: String,
    pub bind_addr: String,
    pub database_url: String,
    pub redis_url: String,
    pub nats_url: String,
    pub master_key: Vec<u8>,
    pub hmac_key: Vec<u8>,
    pub task_lease_seconds: u64,
    pub audit_anchor_interval_seconds: u64,
}

impl AppConfig {
    pub fn load() -> Self {
        let mk_b64 = env::var("MASTER_KEY").unwrap_or_else(|_| "".into());
        let master_key = base64::Engine::decode(
            &base64::engine::general_purpose::STANDARD,
            mk_b64.as_bytes(),
        )
        .unwrap_or_else(|_| vec![0u8; 32]);
        assert_eq!(master_key.len(), 32, "MASTER_KEY must be 32 bytes");

        Self {
            env_name: env::var("APP_ENV").unwrap_or_else(|_| "development".into()),
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into()),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL required"),
            redis_url: env::var("REDIS_URL").expect("REDIS_URL required"),
            nats_url: env::var("NATS_URL").expect("NATS_URL required"),
            master_key,
            hmac_key: env::var("HMAC_KEY").unwrap_or_default().into_bytes(),
            task_lease_seconds: env::var("TASK_LEASE_SECONDS")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(300),
            audit_anchor_interval_seconds: env::var("AUDIT_ANCHOR_INTERVAL_SECONDS")
                .ok().and_then(|v| v.parse().ok()).unwrap_or(60),
        }
    }
}
