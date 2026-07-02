// handlers/organizations.rs — CRUD for organizations + members

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;
use validator::Validate;

use crate::{
    AppState,
    error::{AppError, Result},
    middleware::auth::AuthUser,
    models::{
        audit_log::CreateAuditLog,
        membership::AddMemberRequest,
        organization::{CreateOrgRequest, Organization, UpdateOrgRequest},
    },
    repositories::{audit_log, membership, organization},
    services::auth::has_permission,
};

#[derive(Deserialize)]
pub struct Pagination {
    #[serde(default = "default_limit")]
    limit: i64,
    #[serde(default)]
    offset: i64,
}
fn default_limit() -> i64 { 20 }

// POST /organizations
pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(req): Json<CreateOrgRequest>,
) -> Result<Json<Organization>> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    let org = organization::create(
        &state.db, &req.name, &req.slug,
        req.description.as_deref(), auth.user_id
    ).await?;

    audit_log::create(&state.db, CreateAuditLog {
        actor_id:        Some(auth.user_id),
        action:          "organization.created".into(),
        resource_type:   "organization".into(),
        resource_id:     Some(org.id.to_string()),
        organization_id: Some(org.id),
        metadata:        Some(json!({ "name": org.name })),
        ip_address:      None,
    }).await.ok();

    Ok(Json(org))
}

// GET /organizations?limit=20&offset=0
pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(p): Query<Pagination>,
) -> Result<Json<Vec<Organization>>> {
    let orgs = organization::list(&state.db, p.limit, p.offset).await?;
    Ok(Json(orgs))
}

// GET /organizations/:id
pub async fn get_one(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<Organization>> {
    let org = organization::find_by_id(&state.db, id).await?;
    Ok(Json(org))
}

// PATCH /organizations/:id
pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateOrgRequest>,
) -> Result<Json<Organization>> {
    // Check user has permission to update this org
    if !has_permission(&state.db, auth.user_id, id, "organization:update").await {
        return Err(AppError::Forbidden("you don't have permission to update this organization".into()));
    }

    let org = organization::update(
        &state.db, id,
        req.name.as_deref(),
        req.description.as_deref()
    ).await?;

    Ok(Json(org))
}

// POST /organizations/:id/members
pub async fn add_member(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<AddMemberRequest>,
) -> Result<Json<Value>> {
    // Check permission
    if !has_permission(&state.db, auth.user_id, id, "member:add").await {
        return Err(AppError::Forbidden("you don't have permission to add members".into()));
    }

    let m = membership::add(&state.db, req.user_id, id, req.role_id).await?;

    audit_log::create(&state.db, CreateAuditLog {
        actor_id:        Some(auth.user_id),
        action:          "member.added".into(),
        resource_type:   "membership".into(),
        resource_id:     Some(m.id.to_string()),
        organization_id: Some(id),
        metadata:        Some(json!({ "user_id": req.user_id, "role_id": req.role_id })),
        ip_address:      None,
    }).await.ok();

    Ok(Json(json!({ "message": "member added", "membership_id": m.id })))
}

// GET /organizations/:id/members
pub async fn list_members(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>> {
    let members = membership::list_by_org(&state.db, id).await?;
    Ok(Json(json!({ "members": members })))
}

// DELETE /organizations/:id/members/:user_id
pub async fn remove_member(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((org_id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Value>> {
    if !has_permission(&state.db, auth.user_id, org_id, "member:remove").await {
        return Err(AppError::Forbidden("you don't have permission to remove members".into()));
    }

    membership::remove(&state.db, org_id, user_id).await?;
    Ok(Json(json!({ "message": "member removed" })))
}
