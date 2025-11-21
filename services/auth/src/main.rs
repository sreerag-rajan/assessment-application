use anyhow::Context;
use axum::{
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde_json::{json, Value};
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::{info, instrument};

pub mod app_service;
pub mod controller;
pub mod models;
pub mod repository;
pub mod service;

use app_service::{LoginAppService, PasswordResetAppService, SignupAppService};
use controller::http::{
    login_handler, reset_password_handler, signup_handler, validate_token_handler,
};
use repository::{UserRepository, UserRepositoryImpl};
use service::{JwtService, PasswordService, UserService};

#[derive(Clone)]
pub struct AppState {
    signup_service: Arc<SignupAppService>,
    login_service: Arc<LoginAppService>,
    reset_service: Arc<PasswordResetAppService>,
    jwt_service: Arc<JwtService>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize structured JSON logging
    init_logging();

    // Ensure we don't exit silently
    std::panic::set_hook(Box::new(|panic_info| {
        eprintln!("PANIC: {:?}", panic_info);
        std::process::exit(1);
    }));

    let service_name = std::env::var("SERVICE_NAME").unwrap_or_else(|_| "auth".to_string());
    let port = std::env::var("SERVICE_PORT")
        .unwrap_or_else(|_| "8083".to_string())
        .parse::<u16>()
        .unwrap_or(8083);

    // Database connection
    let database_url = std::env::var("DB_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .context("DB_URL or DATABASE_URL environment variable must be set")?;

    info!(
        service = service_name.as_str(),
        category = "system",
        "Connecting to database"
    );

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .context("Failed to connect to database")?;

    // Run migrations
    info!(
        service = service_name.as_str(),
        category = "system",
        "Running database migrations"
    );
    // Note: sqlx::migrate! macro looks for migrations relative to crate root
    // Migrations should be in services/auth/migrations/
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .context("Failed to run migrations")?;

    // JWT configuration
    let jwt_secret = std::env::var("JWT_SECRET")
        .context("JWT_SECRET environment variable must be set")?;
    let jwt_issuer = std::env::var("JWT_ISSUER")
        .unwrap_or_else(|_| "http://localhost:8083".to_string());
    let jwt_audience = std::env::var("JWT_AUDIENCE")
        .unwrap_or_else(|_| "backend-api".to_string());
    let access_token_expiry = std::env::var("JWT_ACCESS_TOKEN_EXPIRY_SECONDS")
        .ok()
        .and_then(|s| s.parse().ok());
    let refresh_token_expiry = std::env::var("JWT_REFRESH_TOKEN_EXPIRY_SECONDS")
        .ok()
        .and_then(|s| s.parse().ok());

    // Initialize repositories
    let user_repository: Arc<dyn UserRepository> = Arc::new(UserRepositoryImpl::new(pool.clone()));

    // Initialize services
    let password_service = Arc::new(PasswordService::new());
    let user_service = Arc::new(UserService::new());
    let jwt_service = Arc::new(JwtService::new(
        jwt_secret,
        jwt_issuer,
        jwt_audience,
        access_token_expiry,
        refresh_token_expiry,
    ));

    // Initialize application services
    let signup_service = Arc::new(SignupAppService::new(
        user_repository.clone(),
        password_service.clone(),
        user_service.clone(),
    ));
    let login_service = Arc::new(LoginAppService::new(
        user_repository.clone(),
        password_service.clone(),
        jwt_service.clone(),
    ));
    let reset_service = Arc::new(PasswordResetAppService::new(user_repository.clone()));

    let state = AppState {
        signup_service,
        login_service,
        reset_service,
        jwt_service,
    };

    info!(
        service = service_name.as_str(),
        port = port,
        category = "system",
        "Starting auth service"
    );

    let app = create_router(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!(
        service = service_name.as_str(),
        address = addr.to_string().as_str(),
        category = "system",
        "Auth service listening"
    );

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn init_logging() {
    let env = std::env::var("ENVIRONMENT").unwrap_or_else(|_| "dev".to_string());
    let service_name = std::env::var("SERVICE_NAME").unwrap_or_else(|_| "auth".to_string());
    let log_level = std::env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());

    tracing_subscriber::fmt()
        .with_env_filter(log_level)
        .json()
        .with_current_span(false)
        .with_span_list(false)
        .with_target(false)
        .with_file(true)
        .with_line_number(true)
        .init();

    // Log initial startup info
    tracing::info!(
        service = service_name.as_str(),
        environment = env.as_str(),
        category = "system",
        "Logging initialized"
    );
}

fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/api/v1/auth/signup", post(signup_handler))
        .route("/api/v1/auth/login", post(login_handler))
        .route("/api/v1/auth/reset-password", post(reset_password_handler))
        .route("/api/v1/auth/validate", post(validate_token_handler))
        .layer(
            tower_http::trace::TraceLayer::new_for_http()
                .make_span_with(|request: &axum::http::Request<_>| {
                    let request_id = request
                        .headers()
                        .get("x-request-trace")
                        .and_then(|h| h.to_str().ok())
                        .unwrap_or("unknown")
                        .to_string();

                    tracing::info_span!(
                        "http_request",
                        http.method = %request.method(),
                        http.route = %request.uri().path(),
                        request_id = request_id.as_str(),
                        category = "api"
                    )
                })
                .on_request(|_request: &axum::http::Request<_>, _span: &tracing::Span| {
                    tracing::info!(
                        category = "api",
                        "Incoming request"
                    );
                })
                .on_response(
                    |_response: &axum::http::Response<_>,
                     latency: std::time::Duration,
                     _span: &tracing::Span| {
                        tracing::info!(
                            category = "api",
                            duration_ms = latency.as_millis() as u64,
                            "Request completed"
                        );
                    },
                ),
        )
        .with_state(state)
}

#[instrument(skip_all, fields(category = "api"))]
async fn health_handler() -> (StatusCode, Json<Value>) {
    let service_name = std::env::var("SERVICE_NAME").unwrap_or_else(|_| "auth".to_string());

    info!(
        service = service_name.as_str(),
        category = "api",
        "Health check requested"
    );

    (
        StatusCode::OK,
        Json(json!({
            "status": "ok",
            "service": service_name,
        })),
    )
}
