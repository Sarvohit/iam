use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct Membership {
    pub id:              Uuid,
    pub user_id:         Uuid,
    pub organization_id: Uuid,
    pub role_id:         Uuid,
    pub joined_at:       DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct AddMemberRequest {
    pub user_id: Uuid,
    pub role_id: Uuid,
}

#[derive(Debug, sqlx::FromRow, Serialize)]
pub struct MemberResponse {
    pub membership_id:   Uuid,
    pub user_id:         Uuid,
    pub user_email:      String,
    pub user_name:       String,
    pub organization_id: Uuid,
    pub role_id:         Uuid,
    pub role_name:       String,
    pub joined_at:       DateTime<Utc>,
}
