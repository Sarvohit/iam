use sqlx::PgPool;
use uuid::Uuid;
use crate::{error::{AppError, Result}, models::audit_log::{AuditLog, CreateAuditLog}};

pub async fn create(pool: &PgPool, entry: CreateAuditLog) -> Result<AuditLog> {
    sqlx::query_as::<_, AuditLog>(
        "INSERT INTO audit_logs (actor_id,action,resource_type,resource_id,organization_id,metadata,ip_address) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING *"
    )
    .bind(entry.actor_id).bind(entry.action).bind(entry.resource_type)
    .bind(entry.resource_id).bind(entry.organization_id).bind(entry.metadata).bind(entry.ip_address)
    .fetch_one(pool).await.map_err(AppError::from)
}

pub async fn list(pool: &PgPool, org_id: Option<Uuid>, limit: i64, offset: i64) -> Result<Vec<AuditLog>> {
    if let Some(oid) = org_id {
        sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs WHERE organization_id=$1 ORDER BY created_at DESC LIMIT $2 OFFSET $3"
        )
        .bind(oid).bind(limit).bind(offset).fetch_all(pool).await.map_err(AppError::from)
    } else {
        sqlx::query_as::<_, AuditLog>(
            "SELECT * FROM audit_logs ORDER BY created_at DESC LIMIT $1 OFFSET $2"
        )
        .bind(limit).bind(offset).fetch_all(pool).await.map_err(AppError::from)
    }
}
