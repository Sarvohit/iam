use sqlx::PgPool;
use uuid::Uuid;
use crate::{error::{AppError, Result}, models::organization::Organization};

pub async fn create(pool: &PgPool, name: &str, slug: &str, description: Option<&str>, created_by: Uuid) -> Result<Organization> {
    sqlx::query_as::<_, Organization>(
        "INSERT INTO organizations (name,slug,description,created_by) VALUES ($1,$2,$3,$4) RETURNING *"
    )
    .bind(name).bind(slug).bind(description).bind(created_by)
    .fetch_one(pool).await
    .map_err(|e| match e {
        sqlx::Error::Database(db) if db.constraint() == Some("organizations_slug_key") =>
            AppError::Conflict("slug already taken".into()),
        _ => AppError::from(e),
    })
}

pub async fn list(pool: &PgPool, limit: i64, offset: i64) -> Result<Vec<Organization>> {
    sqlx::query_as::<_, Organization>(
        "SELECT * FROM organizations ORDER BY created_at DESC LIMIT $1 OFFSET $2"
    )
    .bind(limit).bind(offset).fetch_all(pool).await.map_err(AppError::from)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Organization> {
    sqlx::query_as::<_, Organization>("SELECT * FROM organizations WHERE id=$1")
        .bind(id).fetch_one(pool).await
        .map_err(|_| AppError::NotFound(format!("organization {} not found", id)))
}

pub async fn update(pool: &PgPool, id: Uuid, name: Option<&str>, description: Option<&str>) -> Result<Organization> {
    sqlx::query_as::<_, Organization>(
        "UPDATE organizations SET name=COALESCE($1,name), description=COALESCE($2,description), updated_at=NOW() WHERE id=$3 RETURNING *"
    )
    .bind(name).bind(description).bind(id)
    .fetch_one(pool).await.map_err(AppError::from)
}
