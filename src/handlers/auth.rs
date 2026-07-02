// handlers/auth.rs — POST /auth/register, /auth/login, /auth/refresh, /auth/logout

use axum::{extract::State, Json};
use chrono::Utc;
use serde_json::{json, Value};
use validator::Validate;

use crate::{
    AppState,
    error::{AppError, Result},
    middleware::auth::AuthUser,
    models::{
        session::{AuthResponse, LogoutRequest, RefreshRequest},
        user::{LoginRequest, RegisterRequest, UserResponse},
    },
    repositories::{audit_log, session, user},
    models::audit_log::CreateAuditLog,
    services::password,
};

// POST /auth/register
pub async fn register(
    State(state): State<AppState>,
    Json(req):    Json<RegisterRequest>,
) -> Result<Json<UserResponse>> {
    // Validate input (email format, min lengths etc.)
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    // Hash the password before storing
    let hash = password::hash_password(&req.password)?;

    // Create the user
    let u = user::create(&state.db, &req.email, &req.name, &hash).await?;

    // Write audit log
    audit_log::create(&state.db, CreateAuditLog {
        actor_id:        Some(u.id),
        action:          "user.registered".into(),
        resource_type:   "user".into(),
        resource_id:     Some(u.id.to_string()),
        organization_id: None,
        metadata:        Some(json!({ "email": u.email })),
        ip_address:      None,
    }).await.ok(); // don't fail the request if audit log fails

    Ok(Json(u.into()))
}

// POST /auth/login
pub async fn login(
    State(state): State<AppState>,
    Json(req):    Json<LoginRequest>,
) -> Result<Json<AuthResponse>> {
    req.validate().map_err(|e| AppError::BadRequest(e.to_string()))?;

    // Find user by email
    let u = user::find_by_email(&state.db, &req.email).await
        .map_err(|_| AppError::Unauthorized("invalid email or password".into()))?;

    // Verify password
    let ok = password::verify_password(&req.password, &u.password_hash)?;
    if !ok {
        return Err(AppError::Unauthorized("invalid email or password".into()));
    }

    // Create tokens
    let access_token  = state.jwt.create_access_token(u.id)?;
    let refresh_token = state.jwt.create_refresh_token(u.id)?;

    // Save the session (refresh token stored so we can revoke it)
    let expires_at = Utc::now() + chrono::Duration::days(state.config.jwt_refresh_expiry_days);
    session::create(&state.db, u.id, &refresh_token, None, None, expires_at).await?;

    // Audit log
    audit_log::create(&state.db, CreateAuditLog {
        actor_id:        Some(u.id),
        action:          "user.logged_in".into(),
        resource_type:   "session".into(),
        resource_id:     None,
        organization_id: None,
        metadata:        None,
        ip_address:      None,
    }).await.ok();

    Ok(Json(AuthResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".into(),
    }))
}

// POST /auth/refresh — get a new access token using a refresh token
pub async fn refresh(
    State(state): State<AppState>,
    Json(req):    Json<RefreshRequest>,
) -> Result<Json<AuthResponse>> {
    // Validate the refresh token JWT itself
    let claims = state.jwt.validate(&req.refresh_token)?;
    if claims.kind != "refresh" {
        return Err(AppError::Unauthorized("expected a refresh token".into()));
    }

    // Check it exists in the sessions table (not revoked)
    let sess = session::find_by_refresh_token(&state.db, &req.refresh_token).await?;
    if sess.revoked_at.is_some() {
        return Err(AppError::Unauthorized("session has been revoked".into()));
    }
    if sess.expires_at < Utc::now() {
        return Err(AppError::Unauthorized("session has expired".into()));
    }

    let user_id = sess.user_id;

    // Rotate tokens: revoke old refresh token, issue new pair
    session::revoke_by_token(&state.db, &req.refresh_token).await?;

    let new_access  = state.jwt.create_access_token(user_id)?;
    let new_refresh = state.jwt.create_refresh_token(user_id)?;
    let expires_at  = Utc::now() + chrono::Duration::days(state.config.jwt_refresh_expiry_days);
    session::create(&state.db, user_id, &new_refresh, None, None, expires_at).await?;

    Ok(Json(AuthResponse {
        access_token:  new_access,
        refresh_token: new_refresh,
        token_type:    "Bearer".into(),
    }))
}

// POST /auth/logout
pub async fn logout(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<LogoutRequest>,
) -> Result<Json<Value>> {
    session::revoke_by_token(&state.db, &req.refresh_token).await?;

    audit_log::create(&state.db, CreateAuditLog {
        actor_id:        Some(auth.user_id),
        action:          "user.logged_out".into(),
        resource_type:   "session".into(),
        resource_id:     None,
        organization_id: None,
        metadata:        None,
        ip_address:      None,
    }).await.ok();

    Ok(Json(json!({ "message": "logged out successfully" })))
}
