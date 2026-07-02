use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;
use crate::{error::{AppError, Result}, models::api_key::ApiKey};

pub async fn create(pool: &PgPool, org_id: Uuid, user_id: Uuid, name: &str, desc: Option<&str>, hash: &str, prefix: &str, scopes: &[String], expires: Option<DateTime<Utc>>) -> Result<ApiKey> {
    sqlx::query_as::<_, ApiKey>(
        "INSERT INTO api_keys (organization_id,created_by,name,description,key_hash,key_prefix,scopes,expires_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING *"
    )
    .bind(org_id).bind(user_id).bind(name).bind(desc).bind(hash).bind(prefix).bind(scopes).bind(expires)
    .fetch_one(pool).await.map_err(AppError::from)
}

pub async fn list_by_org(pool: &PgPool, org_id: Uuid) -> Result<Vec<ApiKey>> {
    sqlx::query_as::<_, ApiKey>(
        "SELECT * FROM api_keys WHERE organization_id=$1 AND revoked_at IS NULL ORDER BY created_at DESC"
    )
    .bind(org_id).fetch_all(pool).await.map_err(AppError::from)
}

pub async fn revoke(pool: &PgPool, id: Uuid, org_id: Uuid) -> Result<()> {
    let r = sqlx::query("UPDATE api_keys SET revoked_at=NOW() WHERE id=$1 AND organization_id=$2")
        .bind(id).bind(org_id).execute(pool).await.map_err(AppError::from)?;
    if r.rows_affected() == 0 { return Err(AppError::NotFound("api key not found".into())); }
    Ok(())
}
