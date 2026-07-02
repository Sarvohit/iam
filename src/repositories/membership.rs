use sqlx::PgPool;
use uuid::Uuid;
use crate::{error::{AppError, Result}, models::membership::{Membership, MemberResponse}};

pub async fn add(pool: &PgPool, user_id: Uuid, org_id: Uuid, role_id: Uuid) -> Result<Membership> {
    sqlx::query_as::<_, Membership>(
        "INSERT INTO memberships (user_id,organization_id,role_id) VALUES ($1,$2,$3) RETURNING *"
    )
    .bind(user_id).bind(org_id).bind(role_id)
    .fetch_one(pool).await
    .map_err(|e| match e {
        sqlx::Error::Database(db) if db.constraint() == Some("memberships_user_id_organization_id_key") =>
            AppError::Conflict("user is already a member of this organization".into()),
        _ => AppError::from(e),
    })
}

pub async fn list_by_org(pool: &PgPool, org_id: Uuid) -> Result<Vec<MemberResponse>> {
    sqlx::query_as::<_, MemberResponse>(
        r#"SELECT m.id AS membership_id, m.user_id, u.email AS user_email, u.name AS user_name,
                  m.organization_id, m.role_id, r.name AS role_name, m.joined_at
           FROM memberships m
           JOIN users u ON u.id = m.user_id
           JOIN roles r ON r.id = m.role_id
           WHERE m.organization_id = $1 ORDER BY m.joined_at DESC"#
    )
    .bind(org_id).fetch_all(pool).await.map_err(AppError::from)
}

pub async fn remove(pool: &PgPool, org_id: Uuid, user_id: Uuid) -> Result<()> {
    let r = sqlx::query("DELETE FROM memberships WHERE organization_id=$1 AND user_id=$2")
        .bind(org_id).bind(user_id).execute(pool).await.map_err(AppError::from)?;
    if r.rows_affected() == 0 { return Err(AppError::NotFound("membership not found".into())); }
    Ok(())
}

pub async fn find(pool: &PgPool, user_id: Uuid, org_id: Uuid) -> Result<Membership> {
    sqlx::query_as::<_, Membership>("SELECT * FROM memberships WHERE user_id=$1 AND organization_id=$2")
        .bind(user_id).bind(org_id).fetch_one(pool).await
        .map_err(|_| AppError::NotFound("membership not found".into()))
}
