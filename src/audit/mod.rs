pub mod blockchain;
pub mod merkle;
pub mod query;
pub mod verify;

use std::sync::Arc;
use tokio::time::{interval, Duration};
use crate::AppState;

#[derive(Debug, Clone)]
pub struct AuditEvent {
    pub id: String,
    pub actor: String,
    pub action: String,
    pub target: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub correlation_id: String,
}

pub async fn record_event(
    state: &Arc<AppState>,
    actor: &str,
    action: &str,
    target: &str,
) -> Result<(), String> {
    let id = uuid::Uuid::new_v4().to_string();
    let correlation_id = uuid::Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO audit_events (id, actor, action, target, correlation_id) VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(&id)
    .bind(actor)
    .bind(action)
    .bind(target)
    .bind(&correlation_id)
    .execute(&state.pg)
    .await
    .map_err(|e| e.to_string())?;

    Ok(())
}

pub async fn anchor_worker(state: Arc<AppState>) {
    let mut tick = interval(Duration::from_secs(state.cfg.audit_anchor_interval_seconds));
    loop {
        tick.tick().await;
        if let Err(e) = anchor_once(&state).await {
            tracing::warn!(error = %e, "anchor failed");
        }
    }
}

async fn anchor_once(state: &Arc<AppState>) -> Result<(), String> {
    let rows = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT id, actor, action, target FROM audit_events WHERE anchored = FALSE ORDER BY timestamp LIMIT 1000"
    )
    .fetch_all(&state.pg)
    .await
    .map_err(|e| e.to_string())?;

    if rows.is_empty() {
        return Ok(());
    }

    let leaves: Vec<Vec<u8>> = rows
        .iter()
        .map(|(id, actor, action, target)| {
            format!("{}|{}|{}|{}", id, actor, action, target).into_bytes()
        })
        .collect();

    let root = merkle::merkle_root(&leaves);
    let root_hex = hex::encode(&root);
    let anchor_id = uuid::Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO merkle_anchors (id, root_hash, txid) VALUES ($1, $2, $3)"
    )
    .bind(&anchor_id)
    .bind(&root)
    .bind(blockchain::anchor_root(&root))
    .execute(&state.pg)
    .await
    .map_err(|e| e.to_string())?;

    for (id, _, _, _) in &rows {
        sqlx::query("UPDATE audit_events SET anchored = TRUE WHERE id = $1")
            .bind(id)
            .execute(&state.pg)
            .await
            .map_err(|e| e.to_string())?;
    }

    tracing::info!(count = rows.len(), root = %root_hex, "audit anchored");
    Ok(())
}
