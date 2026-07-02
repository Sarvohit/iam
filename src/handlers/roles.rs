use axum::{extract::{Path, State}, Json};
use serde_json::{json, Value};
use uuid::Uuid;
use validator::Validate;

use crate::{
    AppState,
    error::{AppError, Result},
    middleware::auth::AuthUser,
    models::{
        audit_log::CreateAuditLog,
        role::{AssignPermissionRequest, CreateRoleRequest, Role, UpdateRoleRequest},
    },
    repositories::{audit_log, role},
    services::auth::has_permission,
};

// POST /roles
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateRoleRequest>,
) -> Result<Json<Role>> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    if !has_permission(&state.db, auth.user_id, req.organization_id, "role:create").await {
        return Err(AppError::Forbidden("you don't have permission to create roles".into()));
    }

    let r = role::create(&state.db, req.organization_id, &req.name, req.description.as_deref()).await?;

    audit_log::create(&state.db, CreateAuditLog {
        actor_id:        Some(auth.user_id),
        action:          "role.created".into(),
        resource_type:   "role".into(),
        resource_id:     Some(r.id.to_string()),
        organization_id: Some(req.organization_id),
        metadata:        Some(json!({ "name": r.name })),
        ip_address:      None,
    }).await.ok();

    Ok(Json(r))
}

// GET /roles?org_id=...
pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, Uuid>>,
) -> Result<Json<Vec<Role>>> {
    let org_id = params.get("org_id").copied()
        .ok_or_else(|| AppError::BadRequest("org_id query param required".into()))?;
    let roles = role::list_by_org(&state.db, org_id).await?;
    Ok(Json(roles))
}

// PATCH /roles/:id
pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateRoleRequest>,
) -> Result<Json<Role>> {
    let existing = role::find_by_id(&state.db, id).await?;
    if !has_permission(&state.db, auth.user_id, existing.organization_id, "role:update").await {
        return Err(AppError::Forbidden("you don't have permission to update roles".into()));
    }
    let r = role::update(&state.db, id, req.name.as_deref(), req.description.as_deref()).await?;
    Ok(Json(r))
}

// DELETE /roles/:id
pub async fn delete(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>> {
    let existing = role::find_by_id(&state.db, id).await?;
    if !has_permission(&state.db, auth.user_id, existing.organization_id, "role:delete").await {
        return Err(AppError::Forbidden("you don't have permission to delete roles".into()));
    }
    role::delete(&state.db, id).await?;
    Ok(Json(json!({ "message": "role deleted" })))
}

// POST /roles/:id/permissions
pub async fn assign_permission(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AssignPermissionRequest>,
) -> Result<Json<Value>> {
    let existing = role::find_by_id(&state.db, id).await?;
    if !has_permission(&state.db, auth.user_id, existing.organization_id, "permission:assign").await {
        return Err(AppError::Forbidden("you don't have permission to assign permissions".into()));
    }
    role::assign_permission(&state.db, id, req.permission_id).await?;

    audit_log::create(&state.db, CreateAuditLog {
        actor_id:        Some(auth.user_id),
        action:          "permission.assigned".into(),
        resource_type:   "role".into(),
        resource_id:     Some(id.to_string()),
        organization_id: Some(existing.organization_id),
        metadata:        Some(json!({ "permission_id": req.permission_id })),
        ip_address:      None,
    }).await.ok();

    Ok(Json(json!({ "message": "permission assigned" })))
}

// DELETE /roles/:id/permissions/:perm_id
pub async fn remove_permission(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((role_id, perm_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>> {
    let existing = role::find_by_id(&state.db, role_id).await?;
    if !has_permission(&state.db, auth.user_id, existing.organization_id, "permission:assign").await {
        return Err(AppError::Forbidden("you don't have permission to manage permissions".into()));
    }
    role::remove_permission(&state.db, role_id, perm_id).await?;
    Ok(Json(json!({ "message": "permission removed" })))
}
