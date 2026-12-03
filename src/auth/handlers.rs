use axum::{
    extract::{Extension, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    auth::mfa::verify_totp,
    db::PgPool,
    gateway::state::AppState,
};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub totp_code: Option<String>,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub session_token: String,
    pub operator_id: Uuid,
    pub role: String,
}

#[derive(Serialize)]
pub struct LogoutResponse {
    pub revoked: bool,
}

#[derive(Serialize)]
pub struct ErrorBody {
    pub error: String,
}

#[derive(sqlx::FromRow)]
struct OperatorAuthRow {
    id: Uuid,
    password_hash: String,
    totp_secret_b32: Option<String>,
    role: String,
    active: bool,
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<(StatusCode, Json<LoginResponse>), (StatusCode, Json<ErrorBody>)> {
    let pg: &PgPool = &state.pg;

    let row = sqlx::query_as::<_, OperatorAuthRow>(
        r#"
        SELECT id, password_hash, totp_secret_b32, role, active
        FROM operators
        WHERE username = $1
        "#,
    )
    .bind(payload.username.trim())
    .fetch_optional(pg)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody {
                error: "database error".into(),
            }),
        )
    })?;

    let Some(op) = row else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorBody {
                error: "invalid credentials".into(),
            }),
        ));
    };

    if !op.active || !verify_password(&payload.password, &op.password_hash) {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorBody {
                error: "invalid credentials".into(),
            }),
        ));
    }

    if let Some(secret) = op.totp_secret_b32.as_deref() {
        let code = payload.totp_code.as_deref().unwrap_or("");
        if !verify_totp(secret, code) {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(ErrorBody {
                    error: "invalid mfa code".into(),
                }),
            ));
        }
    }

    let token = format!("sess_{}_{}", Uuid::new_v4(), Uuid::new_v4().simple());

    sqlx::query(
        r#"
        INSERT INTO sessions (token, operator_id, expires_at)
        VALUES ($1, $2, NOW() + INTERVAL '12 hours')
        "#,
    )
    .bind(&token)
    .bind(op.id)
    .execute(pg)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody {
                error: "failed to create session".into(),
            }),
        )
    })?;

    Ok((
        StatusCode::OK,
        Json(LoginResponse {
            session_token: token,
            operator_id: op.id,
            role: op.role,
        }),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    session_token: Option<Extension<String>>,
) -> Result<(StatusCode, Json<LogoutResponse>), (StatusCode, Json<ErrorBody>)> {
    let token = session_token
        .map(|ext| ext.0)
        .or_else(|| extract_bearer_token(&headers));

    let Some(token) = token else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorBody {
                error: "missing session token".into(),
            }),
        ));
    };

    sqlx::query("DELETE FROM sessions WHERE token = $1")
        .bind(token)
        .execute(&state.pg)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorBody {
                    error: "failed to revoke session".into(),
                }),
            )
        })?;

    Ok((StatusCode::OK, Json(LogoutResponse { revoked: true })))
}

fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    let token = raw.strip_prefix("Bearer ").unwrap_or(raw).trim();
    if token.is_empty() {
        None
    } else {
        Some(token.to_string())
    }
}

fn verify_password(plain: &str, stored_hash: &str) -> bool {
    // Replace with argon2::Argon2::default().verify_password(...) once `argon2` is in Cargo.toml.
    if plain.is_empty() || stored_hash.is_empty() {
        return false;
    }
    let a = plain.as_bytes();
    let b = stored_hash.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}