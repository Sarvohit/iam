use axum::{extract::{Query, State}, Json};
use serde::Deserialize;
use uuid::Uuid;
use crate::{
    AppState,
    error::Result,
    middleware::auth::AuthUser,
    models::audit_log::AuditLog,
    repositories::audit_log,
};

#[derive(Deserialize)]
pub struct AuditQuery {
    org_id: Option<Uuid>,
    #[serde(default = "default_limit")]
    limit:  i64,
    #[serde(default)]
    offset: i64,
}
fn default_limit() -> i64 { 50 }

// GET /audit-logs?org_id=...&limit=50&offset=0
pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(q): Query<AuditQuery>,
) -> Result<Json<Vec<AuditLog>>> {
    let logs = audit_log::list(&state.db, q.org_id, q.limit, q.offset).await?;
    Ok(Json(logs))
}
