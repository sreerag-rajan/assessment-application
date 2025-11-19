use axum::{
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use serde_json::{json, Value};
use std::net::SocketAddr;
use tracing::{info, instrument};

fn main() {
    // Force immediate output - use both stdout and stderr
    println!("=== PERMISSION SERVICE STARTING ===");
    eprintln!("=== PERMISSION SERVICE STARTING (stderr) ===");
    
    // Flush immediately
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    
    // Set panic hook BEFORE anything else
    std::panic::set_hook(Box::new(|panic_info| {
        eprintln!("PANIC: {:?}", panic_info);
        std::process::exit(1);
    }));
    
    // Create runtime manually to ensure it stays alive
    let rt = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
    
    println!("=== TOKIO RUNTIME CREATED ===");
    let _ = std::io::stdout().flush();
    
    // Block on the async main
    if let Err(e) = rt.block_on(async_main()) {
        eprintln!("Fatal error: {:?}", e);
        std::process::exit(1);
    }
    
    // This should never be reached if axum::serve is working
    eprintln!("=== UNEXPECTED EXIT ===");
    std::process::exit(1);
}

async fn async_main() -> anyhow::Result<()> {
    // Initialize structured JSON logging
    init_logging();

    let service_name = std::env::var("SERVICE_NAME").unwrap_or_else(|_| "permission".to_string());
    let port = std::env::var("SERVICE_PORT")
        .unwrap_or_else(|_| "8082".to_string())
        .parse::<u16>()
        .unwrap_or(8082);

    info!(
        service = service_name.as_str(),
        port = port,
        category = "system",
        "Starting permission service"
    );

    let app = create_router();

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    info!(
        service = service_name.as_str(),
        address = addr.to_string().as_str(),
        category = "system",
        "Permission service listening"
    );

    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    // This should run forever
    axum::serve(listener, app).await?;
    
    Ok(())
}

fn init_logging() {
    let env = std::env::var("ENVIRONMENT").unwrap_or_else(|_| "dev".to_string());
    let service_name = std::env::var("SERVICE_NAME").unwrap_or_else(|_| "permission".to_string());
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

fn create_router() -> Router {
    Router::new()
        .route("/health", get(health_handler))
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
}

#[instrument(skip_all, fields(category = "api"))]
async fn health_handler() -> (StatusCode, Json<Value>) {
    let service_name = std::env::var("SERVICE_NAME").unwrap_or_else(|_| "permission".to_string());
    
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

