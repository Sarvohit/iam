use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};
use uuid::Uuid;
use crate::{
    AppState,
    error::Result,
    middleware::auth::AuthUser,
    models::session::Session,
    repositories::session,
};

// GET /sessions — list all active sessions for current user
pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Vec<Session>>> {
    let sessions = session::list_active_by_user(&state.db, auth.user_id).await?;
    Ok(Json(sessions))
}

// DELETE /sessions/:id — revoke a specific session
pub async fn revoke(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>> {
    session::revoke(&state.db, id, auth.user_id).await?;
    Ok(Json(json!({ "message": "session revoked" })))
}
