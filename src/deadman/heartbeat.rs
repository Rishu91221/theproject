use std::sync::Arc;
use tokio::time::{interval, Duration};
use crate::AppState;

pub const HEARTBEAT_TIMEOUT_SECONDS: i64 = 43200; // 12 hours

pub fn check_heartbeat(last_ts: i64, now_ts: i64, timeout: i64) -> bool {
    (now_ts - last_ts) > timeout
}

pub async fn run_monitor(state: Arc<AppState>) {
    let mut tick = interval(Duration::from_secs(300));
    loop {
        tick.tick().await;
        if check_once(&state).await {
            tracing::error!("deadman triggered");
            destruct::trigger(&state).await;
            break;
        }
    }
}

use super::destruct;

async fn check_once(state: &Arc<AppState>) -> bool {
    let row = sqlx::query_as::<_, (i64, bool)>(
        "SELECT EXTRACT(EPOCH FROM last_heartbeat)::bigint, armed FROM deadman_state LIMIT 1"
    )
    .fetch_optional(&state.pg)
    .await;

    match row {
        Ok(Some((last_ts, true))) => {
            let now_ts = chrono::Utc::now().timestamp();
            check_heartbeat(last_ts, now_ts, HEARTBEAT_TIMEOUT_SECONDS)
        }
        _ => false,
    }
}
