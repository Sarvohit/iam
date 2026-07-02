// error.rs — Unified error type for the whole application
//
// Every handler returns Result<Json<T>, AppError>.
// AppError implements IntoResponse so Axum can turn it into an HTTP response
// with the right status code and JSON body automatically.

use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found: {0}")]
    NotFound(String),

    #[error("unauthorized: {0}")]
    Unauthorized(String),

    #[error("forbidden: {0}")]
    Forbidden(String),

    #[error("bad request: {0}")]
    BadRequest(String),

    #[error("conflict: {0}")]
    Conflict(String),

    #[error("internal server error: {0}")]
    Internal(String),
}

// This is what makes Axum return proper JSON error responses.
// Every error becomes: { "error": "message here" } with the right HTTP status.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::NotFound(msg)      => (StatusCode::NOT_FOUND,            msg.clone()),
            AppError::Unauthorized(msg)  => (StatusCode::UNAUTHORIZED,         msg.clone()),
            AppError::Forbidden(msg)     => (StatusCode::FORBIDDEN,            msg.clone()),
            AppError::BadRequest(msg)    => (StatusCode::BAD_REQUEST,          msg.clone()),
            AppError::Conflict(msg)      => (StatusCode::CONFLICT,             msg.clone()),
            AppError::Internal(msg)      => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
        };

        tracing::error!("AppError: {} — {}", status, message);

        (status, Json(json!({ "error": message }))).into_response()
    }
}

// Auto-convert database errors into AppError::Internal
impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => AppError::NotFound("record not found".into()),
            _ => AppError::Internal(format!("database error: {}", e)),
        }
    }
}

// Shortcut type alias — every handler returns this
pub type Result<T> = std::result::Result<T, AppError>;
