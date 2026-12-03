use axum::{routing::get, Router};
use chrono::Utc;
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tracing::info;

mod artifact;
mod audit;
mod auth;
mod config;
mod crypto;
mod db;
mod deadman;
mod device;
mod gateway;
mod task;
mod telemetry;

use config::AppConfig;
use gateway::rate_limit::RateLimiter;
use gateway::state::AppState;

async fn health_check() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "service": "platform-control-plane",
        "status": "healthy",
        "timestamp": Utc::now().to_rfc3339(),
    }))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init_logging();
    let cfg = AppConfig::load();
    info!(env = %cfg.env_name, "starting control plane");

    let pg = db::connect(&cfg.database_url).await?;
    sqlx::migrate!("./src/db/migrations").run(&pg).await?;
    info!("database connected and migrated");

    let redis = db::redis::RedisClient::connect(&cfg.redis_url).await?;
    info!("redis connected");

    let nats = async_nats::connect(&cfg.nats_url).await?;
    info!("nats connected");

    let limiter = RateLimiter::new(300, 60);

    let state = Arc::new(AppState {
        cfg: cfg.clone(),
        limiter: Arc::new(limiter),
        pg: pg.clone(),
        redis: Arc::new(tokio::sync::Mutex::new(redis)),
        nats: nats.clone(),
    });

    // Background workers
    let expiry_state = state.clone();
    tokio::spawn(async move {
        task::expiry::run_sweeper(expiry_state).await;
    });

    let anchor_state = state.clone();
    tokio::spawn(async move {
        audit::anchor_worker(anchor_state).await;
    });

    let deadman_state = state.clone();
    tokio::spawn(async move {
        deadman::heartbeat::run_monitor(deadman_state).await;
    });

    let router = Router::new()
        .route("/health", get(health_check))
        .merge(gateway::routes::build_router())
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = TcpListener::bind(&cfg.bind_addr).await?;
    info!(addr = %cfg.bind_addr, "listening on HTTP");
    axum::serve(listener, router).await?;
    Ok(())
}
