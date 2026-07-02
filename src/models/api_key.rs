use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct ApiKey {
    pub id:              Uuid,
    pub organization_id: Uuid,
    pub created_by:      Uuid,
    pub name:            String,
    pub description:     Option<String>,
    pub key_hash:        String,      // stored hash — never returned in API
    pub key_prefix:      String,      // first 8 chars — safe to show
    pub scopes:          Vec<String>,
    pub expires_at:      Option<DateTime<Utc>>,
    pub revoked_at:      Option<DateTime<Utc>>,
    pub last_used_at:    Option<DateTime<Utc>>,
    pub created_at:      DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateApiKeyRequest {
    pub organization_id: Uuid,
    pub name:            String,
    pub description:     Option<String>,
    pub scopes:          Vec<String>,
    pub expires_at:      Option<DateTime<Utc>>,
}

// The response when creating a key — includes the plain-text key ONCE
#[derive(Debug, Serialize)]
pub struct CreateApiKeyResponse {
    pub id:         Uuid,
    pub name:       String,
    pub key:        String,    // shown only this ONE time — user must save it
    pub key_prefix: String,
    pub scopes:     Vec<String>,
    pub created_at: DateTime<Utc>,
}

// Safe response for listing keys — no plain key, only prefix
#[derive(Debug, Serialize)]
pub struct ApiKeyResponse {
    pub id:          Uuid,
    pub name:        String,
    pub description: Option<String>,
    pub key_prefix:  String,
    pub scopes:      Vec<String>,
    pub expires_at:  Option<DateTime<Utc>>,
    pub revoked_at:  Option<DateTime<Utc>>,
    pub created_at:  DateTime<Utc>,
}

impl From<ApiKey> for ApiKeyResponse {
    fn from(k: ApiKey) -> Self {
        ApiKeyResponse {
            id:          k.id,
            name:        k.name,
            description: k.description,
            key_prefix:  k.key_prefix,
            scopes:      k.scopes,
            expires_at:  k.expires_at,
            revoked_at:  k.revoked_at,
            created_at:  k.created_at,
        }
    }
}
