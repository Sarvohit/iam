// Integration tests
// These test the full HTTP flow end-to-end.
// They require a running database — run with:
//   docker compose up -d
//   cargo test

// For now we have unit tests in the service modules (jwt, password).
// Integration tests require a live DB — see the README for how to run them.

#[cfg(test)]
mod unit_tests {
    use crate::*;

    // These tests don't need a database — they test pure logic.

    #[test]
    fn test_password_hash_and_verify() {
        use iam::services::password::{hash_password, verify_password};
        let pw = "mypassword123";
        let hash = hash_password(pw).unwrap();
        assert!(verify_password(pw, &hash).unwrap());
        assert!(!verify_password("wrongpassword", &hash).unwrap());
    }
}
