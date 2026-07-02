// lib.rs — expose modules for integration tests
pub mod config;
pub mod error;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod repositories;
pub mod services;

use sqlx::PgPool;
use services::jwt::JwtService;
use config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub db:     PgPool,
    pub jwt:    std::sync::Arc<JwtService>,
    pub config: AppConfig,
}
