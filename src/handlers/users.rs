// handlers/users.rs — GET /users/me, PATCH /users/me

use axum::{extract::State, Json};
use crate::{
    AppState,
    error::Result,
    middleware::auth::AuthUser,
    models::user::{UpdateProfileRequest, UserResponse},
    repositories::user,
};

// GET /users/me — return the currently logged-in user's profile
pub async fn get_me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<UserResponse>> {
    let u = user::find_by_id(&state.db, auth.user_id).await?;
    Ok(Json(u.into()))
}

// PATCH /users/me — update name
pub async fn update_me(
    State(state): State<AppState>,
    auth:         AuthUser,
    Json(req):    Json<UpdateProfileRequest>,
) -> Result<Json<UserResponse>> {
    if let Some(name) = &req.name {
        let u = user::update_name(&state.db, auth.user_id, name).await?;
        return Ok(Json(u.into()));
    }
    // Nothing to update — just return current profile
    let u = user::find_by_id(&state.db, auth.user_id).await?;
    Ok(Json(u.into()))
}
