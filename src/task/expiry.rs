use std::sync::Arc;
use std::time::Duration;
use tokio::time::interval;
use tracing::{info, warn};

use crate::gateway::state::AppState;

pub async fn run_sweeper(state: Arc<AppState>) {
    let mut tick = interval(Duration::from_secs(60));
    loop {
        tick.tick().await;
        sweep_expired(&state).await;
    }
}

async fn sweep_expired(state: &AppState) {
    let result = sqlx::query(
        "UPDATE tasks SET state = 'failed' WHERE state = 'delivered' AND created_at < NOW() - INTERVAL '5 minutes'",
    )
    .execute(&state.pg)
    .await;

    match result {
        Ok(r) => {
            if r.rows_affected() > 0 {
                info!(count = r.rows_affected(), "expired tasks marked as failed");
            }
        }
        Err(e) => warn!(error = %e, "failed to sweep expired tasks"),
    }
}
