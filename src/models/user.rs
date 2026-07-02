use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

// The full user row as stored in the database.
// Note: password_hash is here but we NEVER include it in API responses.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id:            Uuid,
    pub email:         String,
    pub name:          String,
    pub password_hash: String,   // bcrypt hash — never sent to clients
    pub created_at:    DateTime<Utc>,
    pub updated_at:    DateTime<Utc>,
}

// What we actually send back to the client — no password hash.
#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id:         Uuid,
    pub email:      String,
    pub name:       String,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(u: User) -> Self {
        UserResponse {
            id:         u.id,
            email:      u.email,
            name:       u.name,
            created_at: u.created_at,
        }
    }
}

// Registration request body — what the client sends to POST /auth/register
#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(email(message = "must be a valid email address"))]
    pub email: String,

    #[validate(length(min = 2, message = "name must be at least 2 characters"))]
    pub name: String,

    #[validate(length(min = 8, message = "password must be at least 8 characters"))]
    pub password: String,
}

// Login request body
#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email)]
    pub email: String,
    pub password: String,
}

// Update profile request body
#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProfileRequest {
    #[validate(length(min = 2))]
    pub name: Option<String>,
}
