// services/jwt.rs — JWT token creation and validation
//
// JWT = JSON Web Token. It's a signed string that proves who you are.
// Format: header.payload.signature
//
// We use TWO kinds of tokens:
//   access_token  — short-lived (1 hour), used for every API request
//   refresh_token — long-lived (7 days), used ONLY to get a new access token
//
// The server NEVER stores access tokens — it just checks the signature.
// Refresh tokens ARE stored in the sessions table so we can revoke them.

use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::error::{AppError, Result};

// The data encoded inside a JWT — called "claims"
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub:  String,   // "subject" = user ID
    pub exp:  i64,      // expiry timestamp (Unix seconds)
    pub iat:  i64,      // issued at timestamp
    pub kind: String,   // "access" or "refresh"
}

pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
    access_expiry_hours:  i64,
    refresh_expiry_days:  i64,
}

impl JwtService {
    pub fn new(secret: &str, access_hours: i64, refresh_days: i64) -> Self {
        JwtService {
            encoding_key:        EncodingKey::from_secret(secret.as_bytes()),
            decoding_key:        DecodingKey::from_secret(secret.as_bytes()),
            access_expiry_hours: access_hours,
            refresh_expiry_days: refresh_days,
        }
    }

    // Create a short-lived access token for a user
    pub fn create_access_token(&self, user_id: Uuid) -> Result<String> {
        let now = Utc::now().timestamp();
        let claims = Claims {
            sub:  user_id.to_string(),
            iat:  now,
            exp:  now + (self.access_expiry_hours * 3600),
            kind: "access".into(),
        };
        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| AppError::Internal(format!("failed to create access token: {}", e)))
    }

    // Create a long-lived refresh token for a user
    pub fn create_refresh_token(&self, user_id: Uuid) -> Result<String> {
        let now = Utc::now().timestamp();
        let claims = Claims {
            sub:  user_id.to_string(),
            iat:  now,
            exp:  now + (self.refresh_expiry_days * 86400),
            kind: "refresh".into(),
        };
        encode(&Header::default(), &claims, &self.encoding_key)
            .map_err(|e| AppError::Internal(format!("failed to create refresh token: {}", e)))
    }

    // Validate a token and return its claims, or an error if invalid/expired
    pub fn validate(&self, token: &str) -> Result<Claims> {
        decode::<Claims>(token, &self.decoding_key, &Validation::default())
            .map(|data| data.claims)
            .map_err(|e| AppError::Unauthorized(format!("invalid token: {}", e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_service() -> JwtService {
        JwtService::new("test-secret", 1, 7)
    }

    #[test]
    fn test_access_token_roundtrip() {
        let svc = make_service();
        let user_id = Uuid::new_v4();
        let token = svc.create_access_token(user_id).unwrap();
        let claims = svc.validate(&token).unwrap();
        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.kind, "access");
    }

    #[test]
    fn test_refresh_token_roundtrip() {
        let svc = make_service();
        let user_id = Uuid::new_v4();
        let token = svc.create_refresh_token(user_id).unwrap();
        let claims = svc.validate(&token).unwrap();
        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.kind, "refresh");
    }

    #[test]
    fn test_invalid_token_rejected() {
        let svc = make_service();
        assert!(svc.validate("not.a.valid.token").is_err());
    }
}
