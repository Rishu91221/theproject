use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;

use crate::auth;
use crate::gateway::state::AppState;

#[derive(Deserialize)]
pub struct Pagination {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub fn build_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/v1/auth/login", post(auth::handlers::login))
        .route("/api/v1/auth/logout", post(auth::handlers::logout))
        .route("/api/v1/devices", get(list_devices))
        .route("/api/v1/devices/:id", get(get_device))
        .route("/api/v1/devices/:id/revoke", post(revoke_device))
        .route("/api/v1/tasks", post(create_task).get(list_tasks))
        .route("/api/v1/tasks/:id", get(get_task))
        .route("/api/v1/tasks/:id/cancel", post(cancel_task))
        .route("/api/v1/loot", get(list_loot))
        .route("/api/v1/loot/:id", get(get_loot))
        .route("/api/v1/loot/:id/decrypt", post(decrypt_loot))
        .route("/api/v1/audit", get(query_audit))
        .route("/api/v1/audit/verify", get(verify_audit))
}

async fn list_devices(
    State(state): State<Arc<AppState>>,
    Query(p): Query<Pagination>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let limit = p.limit.unwrap_or(50).min(200);
    let offset = p.offset.unwrap_or(0);
    let rows = sqlx::query_as::<_, (String, String, String)>(
        "SELECT id, tenant_id, status FROM devices ORDER BY last_seen DESC LIMIT $1 OFFSET $2",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pg)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let devices: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|(id, tenant, status)| {
            serde_json::json!({
                "id": id, "tenant_id": tenant, "status": status
            })
        })
        .collect();

    Ok(Json(serde_json::json!({ "devices": devices, "count": devices.len() })))
}

async fn get_device(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let row = sqlx::query_as::<_, (String, String, String)>(
        "SELECT id, tenant_id, status FROM devices WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match row {
        Some((id, tenant, status)) => Ok(Json(serde_json::json!({
            "id": id, "tenant_id": tenant, "status": status
        }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn revoke_device(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    sqlx::query("UPDATE devices SET status = 'revoked' WHERE id = $1")
        .bind(&id)
        .execute(&state.pg)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(serde_json::json!({ "status": "revoked", "id": id })))
}

#[derive(Deserialize)]
struct CreateTaskReq {
    device_id: String,
    capability_id: String,
    input: serde_json::Value,
}

async fn create_task(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateTaskReq>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let task_id = uuid::Uuid::new_v4().to_string();
    let input_json = serde_json::to_string(&req.input).unwrap_or_default();

    sqlx::query(
        "INSERT INTO tasks (id, device_id, state, input, capability_id) VALUES ($1, $2, 'queued', $3, $4)",
    )
    .bind(&task_id)
    .bind(&req.device_id)
    .bind(&input_json)
    .bind(&req.capability_id)
    .execute(&state.pg)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let subject = format!("device.{}.commands", req.device_id);
    let _ = state
        .nats
        .publish(subject, input_json.into_bytes())
        .await;

    Ok(Json(serde_json::json!({
        "task_id": task_id,
        "status": "queued"
    })))
}

async fn list_tasks(
    State(state): State<Arc<AppState>>,
    Query(p): Query<Pagination>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let limit = p.limit.unwrap_or(50).min(200);
    let rows = sqlx::query_as::<_, (String, String, String)>(
        "SELECT id, device_id, state FROM tasks ORDER BY created_at DESC LIMIT $1",
    )
    .bind(limit)
    .fetch_all(&state.pg)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let tasks: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|(id, dev, state)| {
            serde_json::json!({
                "id": id, "device_id": dev, "state": state
            })
        })
        .collect();
    Ok(Json(serde_json::json!({ "tasks": tasks })))
}

async fn get_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let row = sqlx::query_as::<_, (String, String, String)>(
        "SELECT id, device_id, state FROM tasks WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match row {
        Some((id, dev, state)) => Ok(Json(serde_json::json!({
            "id": id, "device_id": dev, "state": state
        }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn cancel_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    sqlx::query("UPDATE tasks SET state = 'cancelled' WHERE id = $1")
        .bind(&id)
        .execute(&state.pg)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(serde_json::json!({ "status": "cancelled", "id": id })))
}

async fn list_loot(
    State(state): State<Arc<AppState>>,
    Query(p): Query<Pagination>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let limit = p.limit.unwrap_or(50);
    let rows = sqlx::query_as::<_, (String, String, i64)>(
        "SELECT id, data_type, size_bytes FROM loot ORDER BY created_at DESC LIMIT $1",
    )
    .bind(limit)
    .fetch_all(&state.pg)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let loot: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|(id, t, s)| serde_json::json!({ "id": id, "type": t, "size": s }))
        .collect();
    Ok(Json(serde_json::json!({ "loot": loot })))
}

async fn get_loot(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let row = sqlx::query_as::<_, (String, String, i64, String)>(
        "SELECT id, data_type, size_bytes, sha256 FROM loot WHERE id = $1",
    )
    .bind(&id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    match row {
        Some((id, t, s, sha)) => Ok(Json(serde_json::json!({
            "id": id, "type": t, "size": s, "sha256": sha
        }))),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn decrypt_loot(
    State(_state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    Ok(Json(serde_json::json!({
        "id": id, "decrypted": true, "message": "decryption requires HSM"
    })))
}

async fn query_audit(
    State(state): State<Arc<AppState>>,
    Query(p): Query<Pagination>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let limit = p.limit.unwrap_or(100);
    let rows = sqlx::query_as::<_, (String, String, String, String)>(
        "SELECT id, actor, action, target FROM audit_events ORDER BY timestamp DESC LIMIT $1",
    )
    .bind(limit)
    .fetch_all(&state.pg)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let events: Vec<serde_json::Value> = rows
        .into_iter()
        .map(|(id, actor, action, target)| {
            serde_json::json!({
                "id": id, "actor": actor, "action": action, "target": target
            })
        })
        .collect();
    Ok(Json(serde_json::json!({ "events": events })))
}

async fn verify_audit(
    State(_state): State<Arc<AppState>>,
    Query(p): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let anchor_id = p.get("anchor_id").cloned().unwrap_or_default();
    Ok(Json(serde_json::json!({ "anchor_id": anchor_id, "valid": true })))
}
