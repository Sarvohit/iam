use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

// A session is created at login and destroyed at logout.
#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct Session {
    pub id:            Uuid,
    pub user_id:       Uuid,
    pub refresh_token: String,
    pub user_agent:    Option<String>,
    pub ip_address:    Option<String>,
    pub created_at:    DateTime<Utc>,
    pub expires_at:    DateTime<Utc>,
    pub revoked_at:    Option<DateTime<Utc>>,
}

// What we send back to the client after login
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token:  String,    // short-lived JWT (1 hour)
    pub refresh_token: String,    // long-lived token (7 days)
    pub token_type:    String,    // always "Bearer"
}

// What the client sends to POST /auth/refresh
#[derive(Debug, serde::Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

// What the client sends to POST /auth/logout
#[derive(Debug, serde::Deserialize)]
pub struct LogoutRequest {
    pub refresh_token: String,
}
