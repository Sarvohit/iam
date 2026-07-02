use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct Organization {
    pub id:          Uuid,
    pub name:        String,
    pub slug:        String,
    pub description: Option<String>,
    pub created_by:  Uuid,
    pub created_at:  DateTime<Utc>,
    pub updated_at:  DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateOrgRequest {
    #[validate(length(min = 2, message = "name must be at least 2 characters"))]
    pub name: String,

    #[validate(length(min = 2, message = "slug must be at least 2 characters"))]
    pub slug: String,

    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateOrgRequest {
    pub name:        Option<String>,
    pub description: Option<String>,
}
