use axum::{extract::State, Json};
use crate::{
    AppState,
    error::Result,
    middleware::auth::AuthUser,
    models::permission::Permission,
    repositories::permission,
};

// GET /permissions
pub async fn list(
    State(state): State<AppState>,
    _auth: AuthUser,
) -> Result<Json<Vec<Permission>>> {
    let perms = permission::list(&state.db).await?;
    Ok(Json(perms))
}
