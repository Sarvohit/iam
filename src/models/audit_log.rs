use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct AuditLog {
    pub id:              Uuid,
    pub actor_id:        Option<Uuid>,
    pub action:          String,
    pub resource_type:   String,
    pub resource_id:     Option<String>,
    pub organization_id: Option<Uuid>,
    pub metadata:        Option<Value>,
    pub ip_address:      Option<String>,
    pub created_at:      DateTime<Utc>,
}

// Used internally to create a log entry
#[derive(Debug)]
pub struct CreateAuditLog {
    pub actor_id:        Option<Uuid>,
    pub action:          String,
    pub resource_type:   String,
    pub resource_id:     Option<String>,
    pub organization_id: Option<Uuid>,
    pub metadata:        Option<Value>,
    pub ip_address:      Option<String>,
}
