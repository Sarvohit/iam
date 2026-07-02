// services/api_key.rs — API key generation
//
// API keys work similarly to passwords:
//   - Generate a random key
//   - Show it to the user ONCE
//   - Store only a hash of it
//   - On each request, hash the provided key and compare

use rand::Rng;
use hex;
use crate::error::{AppError, Result};

// Generate a new API key. Returns (plain_key, hash, prefix).
// plain_key: shown to user once, they must save it
// hash:      stored in the database
// prefix:    first 8 chars, safe to display for identification
pub fn generate_api_key() -> Result<(String, String, String)> {
    // Generate 32 random bytes → 64 hex characters
    let random_bytes: Vec<u8> = rand::thread_rng()
        .sample_iter(&rand::distributions::Standard)
        .take(32)
        .collect();

    let plain_key = format!("iam_{}", hex::encode(&random_bytes));
    let prefix = plain_key[..12].to_string();  // "iam_" + 8 hex chars

    // Hash it with bcrypt (same as passwords)
    let hash = bcrypt::hash(&plain_key, bcrypt::DEFAULT_COST)
        .map_err(|e| AppError::Internal(format!("failed to hash api key: {}", e)))?;

    Ok((plain_key, hash, prefix))
}

// Verify an API key against its stored hash
pub fn verify_api_key(plain_key: &str, hash: &str) -> bool {
    bcrypt::verify(plain_key, hash).unwrap_or(false)
}
