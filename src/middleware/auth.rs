
// middleware/auth.rs — JWT authentication middleware
//
// This is an Axum "extractor". When a handler has `AuthUser` as a parameter,
// Axum automatically runs this code to extract the logged-in user from the
// Authorization header before the handler runs.
//
// If the token is missing or invalid, the request is rejected with 401.
// If valid, the handler receives a clean AuthUser struct.
//
// Usage in a handler:
//   async fn my_handler(auth: AuthUser, ...) { auth.user_id ... }

use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{request::Parts, header::AUTHORIZATION},
    RequestPartsExt,
};
use uuid::Uuid;
use crate::{error::AppError, services::jwt::JwtService};

// What gets injected into handlers that require authentication
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
}

// AppState needs to provide the JwtService. We use a trait so we can test easily.
#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync + axum::extract::FromRef<S>,
    crate::AppState: axum::extract::FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        use axum::extract::State;

        // Extract app state to get JWT service
        let State(app_state): State<crate::AppState> =
            State::from_request_parts(parts, state)
                .await
                .map_err(|_| AppError::Internal("could not extract state".into()))?;

        // Read the Authorization header
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("missing Authorization header".into()))?;

        // Header should be: "Bearer <token>"
        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::Unauthorized("Authorization header must be 'Bearer <token>'".into()))?;

        // Validate the JWT
        let claims = app_state.jwt.validate(token)?;

        // Only accept access tokens, not refresh tokens
        if claims.kind != "access" {
            return Err(AppError::Unauthorized("expected an access token".into()));
        }

        let user_id = claims.sub.parse::<Uuid>()
            .map_err(|_| AppError::Unauthorized("invalid user ID in token".into()))?;

        Ok(AuthUser { user_id })
    }
}
