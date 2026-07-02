// services/auth.rs — Authorization engine (has_permission)
use sqlx::PgPool;
use uuid::Uuid;

pub async fn has_permission(pool: &PgPool, user_id: Uuid, organization_id: Uuid, permission_name: &str) -> bool {
    let result: Result<bool, _> = sqlx::query_scalar(
        r#"SELECT EXISTS (
            SELECT 1 FROM memberships m
            JOIN role_permissions rp ON rp.role_id = m.role_id
            JOIN permissions p       ON p.id = rp.permission_id
            WHERE m.user_id=$1 AND m.organization_id=$2 AND p.name=$3
        )"#
    )
    .bind(user_id).bind(organization_id).bind(permission_name)
    .fetch_one(pool).await;
    result.unwrap_or(false)
}

pub async fn get_user_permissions(pool: &PgPool, user_id: Uuid, organization_id: Uuid) -> Vec<String> {
    sqlx::query_scalar(
        r#"SELECT DISTINCT p.name FROM memberships m
           JOIN role_permissions rp ON rp.role_id = m.role_id
           JOIN permissions p       ON p.id = rp.permission_id
           WHERE m.user_id=$1 AND m.organization_id=$2"#
    )
    .bind(user_id).bind(organization_id)
    .fetch_all(pool).await.unwrap_or_default()
}
