// config/mod.rs — Application configuration
//
// Reads all settings from environment variables (loaded from .env).
// This is the single place where config is defined — no magic strings scattered around.

use std::env;

// AppConfig holds every setting the app needs.
// It's created once at startup and shared across the whole app.
#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url:            String,
    pub jwt_secret:              String,
    pub jwt_access_expiry_hours: i64,
    pub jwt_refresh_expiry_days: i64,
    pub server_host:             String,
    pub server_port:             u16,
}

impl AppConfig {
    // Load reads all env vars. Panics at startup if anything is missing —
    // better to crash immediately than to fail mysteriously later.
    pub fn load() -> Self {
        AppConfig {
            database_url: required("DATABASE_URL"),
            jwt_secret:   required("JWT_SECRET"),
            jwt_access_expiry_hours: env::var("JWT_ACCESS_EXPIRY_HOURS")
                .unwrap_or("1".into()).parse().expect("JWT_ACCESS_EXPIRY_HOURS must be a number"),
            jwt_refresh_expiry_days: env::var("JWT_REFRESH_EXPIRY_DAYS")
                .unwrap_or("7".into()).parse().expect("JWT_REFRESH_EXPIRY_DAYS must be a number"),
            server_host: env::var("SERVER_HOST").unwrap_or("0.0.0.0".into()),
            server_port: env::var("SERVER_PORT").unwrap_or("3000".into())
                .parse().expect("SERVER_PORT must be a number"),
        }
    }
}

// Helper: read a required env var or panic with a helpful message.
fn required(key: &str) -> String {
    env::var(key).unwrap_or_else(|_| panic!("Missing required environment variable: {}", key))
}
