use sqlx::PgPool;
use uuid::Uuid;
use crate::{error::{AppError, Result}, models::user::User};

pub async fn create(pool: &PgPool, email: &str, name: &str, password_hash: &str) -> Result<User> {
    sqlx::query_as::<_, User>(
        "INSERT INTO users (email, name, password_hash) VALUES ($1, $2, $3) RETURNING *"
    )
    .bind(email).bind(name).bind(password_hash)
    .fetch_one(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(db) if db.constraint() == Some("users_email_key") =>
            AppError::Conflict("email already registered".into()),
        _ => AppError::from(e),
    })
}

pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<User> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(email).fetch_one(pool).await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("user not found".into()),
            _ => AppError::from(e),
        })
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<User> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id).fetch_one(pool).await.map_err(AppError::from)
}

pub async fn update_name(pool: &PgPool, id: Uuid, name: &str) -> Result<User> {
    sqlx::query_as::<_, User>(
        "UPDATE users SET name = $1, updated_at = NOW() WHERE id = $2 RETURNING *"
    )
    .bind(name).bind(id).fetch_one(pool).await.map_err(AppError::from)
}
