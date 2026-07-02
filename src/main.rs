// main.rs — Entry point. Wires everything together.
//
// ORDER OF OPERATIONS:
//   1. Load .env file
//   2. Load config from environment variables
//   3. Set up structured logging
//   4. Connect to PostgreSQL
//   5. Run database migrations
//   6. Build the router (all routes)
//   7. Start the HTTP server

// Re-use everything from lib.rs — no duplication
use iam::{AppState, config::AppConfig, services::jwt::JwtService};

use axum::{
    routing::{delete, get, patch, post},
    Router,
};
use sqlx::PgPool;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    // Load .env file (ignore error if file doesn't exist — prod uses real env vars)
    dotenvy::dotenv().ok();

    // Set up tracing (structured logging)
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load config
    let config = AppConfig::load();
    tracing::info!("Starting IAM server on {}:{}", config.server_host, config.server_port);

    // Connect to PostgreSQL
    let pool = PgPool::connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL. Is it running?");

    // Run all pending migrations automatically
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    tracing::info!("Database migrations complete");

    // Build the JWT service
    let jwt = std::sync::Arc::new(JwtService::new(
        &config.jwt_secret,
        config.jwt_access_expiry_hours,
        config.jwt_refresh_expiry_days,
    ));

    // Build shared state
    let state = AppState { db: pool, jwt, config: config.clone() };

    // Build the router with all routes
    let app = Router::new()
        // Health check (no auth required)
        .route("/health", get(health))

        // Auth routes (no auth required — you're not logged in yet!)
        .route("/auth/register", post(handlers::auth::register))
        .route("/auth/login",    post(handlers::auth::login))
        .route("/auth/refresh",  post(handlers::auth::refresh))
        .route("/auth/logout",   post(handlers::auth::logout))

        // User profile (auth required)
        .route("/users/me", get(handlers::users::get_me))
        .route("/users/me", patch(handlers::users::update_me))

        // Organizations
        .route("/organizations",     post(handlers::organizations::create))
        .route("/organizations",     get(handlers::organizations::list))
        .route("/organizations/:id", get(handlers::organizations::get_one))
        .route("/organizations/:id", patch(handlers::organizations::update))

        // Organization members
        .route("/organizations/:id/members",                          post(handlers::organizations::add_member))
        .route("/organizations/:id/members",                          get(handlers::organizations::list_members))
        .route("/organizations/:id/members/:user_id",                 delete(handlers::organizations::remove_member))

        // Roles
        .route("/roles",     post(handlers::roles::create))
        .route("/roles",     get(handlers::roles::list))
        .route("/roles/:id", patch(handlers::roles::update))
        .route("/roles/:id", delete(handlers::roles::delete))

        // Role permissions
        .route("/roles/:id/permissions",              post(handlers::roles::assign_permission))
        .route("/roles/:id/permissions/:perm_id",     delete(handlers::roles::remove_permission))

        // Permissions
        .route("/permissions", get(handlers::permissions::list))

        // Sessions
        .route("/sessions",     get(handlers::sessions::list))
        .route("/sessions/:id", delete(handlers::sessions::revoke))

        // API Keys
        .route("/api-keys",     post(handlers::api_keys::create))
        .route("/api-keys",     get(handlers::api_keys::list))
        .route("/api-keys/:id", delete(handlers::api_keys::revoke))

        // Audit Logs
        .route("/audit-logs", get(handlers::audit_logs::list))

        // Add CORS headers so a browser frontend can call this API
        .layer(CorsLayer::permissive())

        // Inject shared state into every handler
        .with_state(state);

    // Bind and serve
    let addr: SocketAddr = format!("{}:{}", config.server_host, config.server_port)
        .parse()
        .expect("invalid server address");

    tracing::info!("Server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");

    axum::serve(listener, app)
        .await
        .expect("Server failed");
}

// GET /health — simple health check, always returns 200
async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "status": "ok",
        "service": "iam"
    }))
}
