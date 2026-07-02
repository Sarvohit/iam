use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;
use crate::{error::{AppError, Result}, models::session::Session};

pub async fn create(pool: &PgPool, user_id: Uuid, refresh_token: &str, user_agent: Option<&str>, ip_address: Option<&str>, expires_at: DateTime<Utc>) -> Result<Session> {
    sqlx::query_as::<_, Session>(
        "INSERT INTO sessions (user_id, refresh_token, user_agent, ip_address, expires_at) VALUES ($1,$2,$3,$4,$5) RETURNING *"
    )
    .bind(user_id).bind(refresh_token).bind(user_agent).bind(ip_address).bind(expires_at)
    .fetch_one(pool).await.map_err(AppError::from)
}

pub async fn find_by_refresh_token(pool: &PgPool, token: &str) -> Result<Session> {
    sqlx::query_as::<_, Session>("SELECT * FROM sessions WHERE refresh_token = $1")
        .bind(token).fetch_one(pool).await
        .map_err(|_| AppError::Unauthorized("invalid or expired refresh token".into()))
}

pub async fn list_active_by_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<Session>> {
    sqlx::query_as::<_, Session>(
        "SELECT * FROM sessions WHERE user_id=$1 AND revoked_at IS NULL AND expires_at > NOW() ORDER BY created_at DESC"
    )
    .bind(user_id).fetch_all(pool).await.map_err(AppError::from)
}

pub async fn revoke(pool: &PgPool, session_id: Uuid, user_id: Uuid) -> Result<()> {
    let r = sqlx::query("UPDATE sessions SET revoked_at=NOW() WHERE id=$1 AND user_id=$2")
        .bind(session_id).bind(user_id).execute(pool).await.map_err(AppError::from)?;
    if r.rows_affected() == 0 { return Err(AppError::NotFound("session not found".into())); }
    Ok(())
}

pub async fn revoke_by_token(pool: &PgPool, token: &str) -> Result<()> {
    sqlx::query("UPDATE sessions SET revoked_at=NOW() WHERE refresh_token=$1")
        .bind(token).execute(pool).await.map_err(AppError::from)?;
    Ok(())
}
