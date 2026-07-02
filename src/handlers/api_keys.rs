use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::{
    AppState,
    error::{AppError, Result},
    middleware::auth::AuthUser,
    models::{
        api_key::{ApiKeyResponse, CreateApiKeyRequest, CreateApiKeyResponse},
        audit_log::CreateAuditLog,
    },
    repositories::{api_key, audit_log},
    services::{api_key::generate_api_key, auth::has_permission},
};

// POST /api-keys
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateApiKeyRequest>,
) -> Result<Json<CreateApiKeyResponse>> {
    if !has_permission(&state.db, auth.user_id, req.organization_id, "api_key:create").await {
        return Err(AppError::Forbidden("you don't have permission to create API keys".into()));
    }

    // Generate the key — plain text shown ONCE, only hash stored
    let (plain_key, hash, prefix) = generate_api_key()?;

    let key = api_key::create(
        &state.db,
        req.organization_id,
        auth.user_id,
        &req.name,
        req.description.as_deref(),
        &hash,
        &prefix,
        &req.scopes,
        req.expires_at,
    ).await?;

    audit_log::create(&state.db, CreateAuditLog {
        actor_id:        Some(auth.user_id),
        action:          "api_key.created".into(),
        resource_type:   "api_key".into(),
        resource_id:     Some(key.id.to_string()),
        organization_id: Some(req.organization_id),
        metadata:        Some(json!({ "name": key.name })),
        ip_address:      None,
    }).await.ok();

    // Return the plain key — this is the ONLY time it will ever be shown
    Ok(Json(CreateApiKeyResponse {
        id:         key.id,
        name:       key.name,
        key:        plain_key,
        key_prefix: key.key_prefix,
        scopes:     key.scopes,
        created_at: key.created_at,
    }))
}

// GET /api-keys?org_id=...
pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, Uuid>>,
) -> Result<Json<Vec<ApiKeyResponse>>> {
    let org_id = params.get("org_id").copied()
        .ok_or_else(|| AppError::BadRequest("org_id query param required".into()))?;
    let keys = api_key::list_by_org(&state.db, org_id).await?;
    Ok(Json(keys.into_iter().map(ApiKeyResponse::from).collect()))
}

// DELETE /api-keys/:id?org_id=...
pub async fn revoke(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, Uuid>>,
) -> Result<Json<Value>> {
    let org_id = params.get("org_id").copied()
        .ok_or_else(|| AppError::BadRequest("org_id query param required".into()))?;

    if !has_permission(&state.db, auth.user_id, org_id, "api_key:delete").await {
        return Err(AppError::Forbidden("you don't have permission to delete API keys".into()));
    }

    api_key::revoke(&state.db, id, org_id).await?;
    Ok(Json(json!({ "message": "api key revoked" })))
}
