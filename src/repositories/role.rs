use sqlx::PgPool;
use uuid::Uuid;
use crate::{error::{AppError, Result}, models::role::Role};

pub async fn create(pool: &PgPool, org_id: Uuid, name: &str, description: Option<&str>) -> Result<Role> {
    sqlx::query_as::<_, Role>(
        "INSERT INTO roles (organization_id,name,description) VALUES ($1,$2,$3) RETURNING *"
    )
    .bind(org_id).bind(name).bind(description)
    .fetch_one(pool).await
    .map_err(|e| match e {
        sqlx::Error::Database(db) if db.constraint() == Some("roles_organization_id_name_key") =>
            AppError::Conflict("role with that name already exists in this organization".into()),
        _ => AppError::from(e),
    })
}

pub async fn list_by_org(pool: &PgPool, org_id: Uuid) -> Result<Vec<Role>> {
    sqlx::query_as::<_, Role>("SELECT * FROM roles WHERE organization_id=$1 ORDER BY name")
        .bind(org_id).fetch_all(pool).await.map_err(AppError::from)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Role> {
    sqlx::query_as::<_, Role>("SELECT * FROM roles WHERE id=$1")
        .bind(id).fetch_one(pool).await
        .map_err(|_| AppError::NotFound("role not found".into()))
}

pub async fn update(pool: &PgPool, id: Uuid, name: Option<&str>, desc: Option<&str>) -> Result<Role> {
    sqlx::query_as::<_, Role>(
        "UPDATE roles SET name=COALESCE($1,name), description=COALESCE($2,description), updated_at=NOW() WHERE id=$3 RETURNING *"
    )
    .bind(name).bind(desc).bind(id).fetch_one(pool).await.map_err(AppError::from)
}

pub async fn delete(pool: &PgPool, id: Uuid) -> Result<()> {
    sqlx::query("DELETE FROM roles WHERE id=$1").bind(id).execute(pool).await.map_err(AppError::from)?;
    Ok(())
}

pub async fn assign_permission(pool: &PgPool, role_id: Uuid, permission_id: Uuid) -> Result<()> {
    sqlx::query("INSERT INTO role_permissions (role_id,permission_id) VALUES ($1,$2) ON CONFLICT DO NOTHING")
        .bind(role_id).bind(permission_id).execute(pool).await.map_err(AppError::from)?;
    Ok(())
}

pub async fn remove_permission(pool: &PgPool, role_id: Uuid, permission_id: Uuid) -> Result<()> {
    sqlx::query("DELETE FROM role_permissions WHERE role_id=$1 AND permission_id=$2")
        .bind(role_id).bind(permission_id).execute(pool).await.map_err(AppError::from)?;
    Ok(())
}
