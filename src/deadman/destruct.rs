use std::sync::Arc;
use crate::gateway::state::AppState;

pub async fn trigger(state: &Arc<AppState>) {
    tracing::error!("=== DEADMAN TRIGGERED ===");

    if let Err(e) = sqlx::query("UPDATE devices SET status = 'revoked'")
        .execute(&state.pg)
        .await
    {
        tracing::error!(error = %e, "failed to revoke devices");
    }

    if let Err(e) = sqlx::query("DELETE FROM ratchet_state")
        .execute(&state.pg)
        .await
    {
        tracing::error!(error = %e, "failed to wipe ratchet state");
    }

    if let Err(e) = sqlx::query("DELETE FROM dek_history")
        .execute(&state.pg)
        .await
    {
        tracing::error!(error = %e, "failed to wipe dek history");
    }

    if let Err(e) = state
        .nats
        .publish("system.destruct", b"wipe_all".to_vec().into())
        .await
    {
        tracing::error!(error = %e, "failed to broadcast destruct");
    }

    tracing::error!("=== DEADMAN COMPLETE ===");
}
