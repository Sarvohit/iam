use sqlx::PgPool;
use uuid::Uuid;
use crate::{error::{AppError, Result}, models::permission::Permission};

pub async fn list(pool: &PgPool) -> Result<Vec<Permission>> {
    sqlx::query_as::<_, Permission>("SELECT * FROM permissions ORDER BY name")
        .fetch_all(pool).await.map_err(AppError::from)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Permission> {
    sqlx::query_as::<_, Permission>("SELECT * FROM permissions WHERE id=$1")
        .bind(id).fetch_one(pool).await
        .map_err(|_| AppError::NotFound("permission not found".into()))
}

pub async fn create(pool: &PgPool, name: &str, description: Option<&str>) -> Result<Permission> {
    sqlx::query_as::<_, Permission>(
        "INSERT INTO permissions (name,description) VALUES ($1,$2) RETURNING *"
    )
    .bind(name).bind(description).fetch_one(pool).await.map_err(AppError::from)
}
