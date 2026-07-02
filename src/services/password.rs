// services/password.rs — Password hashing and verification
//
// Passwords must NEVER be stored as plain text.
// We use bcrypt which:
//   1. Adds a random "salt" to the password before hashing
//   2. Is intentionally slow to make brute-force attacks hard
//   3. Produces a different hash every time (even for the same password)
//
// To check a password: hash the input and compare with the stored hash.

use bcrypt::{hash, verify, DEFAULT_COST};
use crate::error::{AppError, Result};

// Hash a plain-text password. Call this at registration.
pub fn hash_password(password: &str) -> Result<String> {
    hash(password, DEFAULT_COST)
        .map_err(|e| AppError::Internal(format!("failed to hash password: {}", e)))
}

// Check if a plain-text password matches a stored hash. Call this at login.
pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
    verify(password, hash)
        .map_err(|e| AppError::Internal(format!("failed to verify password: {}", e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_and_verify() {
        let password = "my-secure-password";
        let hashed = hash_password(password).unwrap();

        // Hash should not be the plain text
        assert_ne!(hashed, password);

        // Correct password should verify successfully
        assert!(verify_password(password, &hashed).unwrap());

        // Wrong password should fail
        assert!(!verify_password("wrong-password", &hashed).unwrap());
    }

    #[test]
    fn test_same_password_different_hashes() {
        // bcrypt uses a random salt — same input → different output each time
        let h1 = hash_password("hello123").unwrap();
        let h2 = hash_password("hello123").unwrap();
        assert_ne!(h1, h2);
        // But both should verify correctly
        assert!(verify_password("hello123", &h1).unwrap());
        assert!(verify_password("hello123", &h2).unwrap());
    }
}
