use std::sync::Arc;

use crate::config::AppConfig;
use crate::db;
use crate::gateway::rate_limit::RateLimiter;

/// Shared application state passed to all Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub cfg: AppConfig,
    pub limiter: Arc<RateLimiter>,
    pub pg: db::PgPool,
    pub redis: Arc<tokio::sync::Mutex<db::redis::RedisClient>>,
    pub nats: async_nats::Client,
}
