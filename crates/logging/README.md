# logging

Common logging and tracing utilities for structured JSON logs and OpenTelemetry integration.

## Features

- Structured JSON logging with correlation IDs (request_id, trace_id, span_id)
- OpenTelemetry tracing setup and export to OTLP
- Context propagation helpers for tenant_id, user_id, and domain identifiers
- Consistent field names across all logs

## Usage

### Basic Setup

```rust
use logging::{init_logging, LogContext, set_log_context};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging with service name, environment, and optional OTLP endpoint
    let _tracer_provider = init_logging(
        "assessment",
        "dev",
        Some("http://localhost:4317"), // OTLP endpoint (None to disable tracing)
    )?;

    // Create log context
    let ctx = LogContext::with_new_request_id()
        .with_tenant_id("tenant-1".to_string())
        .with_user_id("user-1".to_string());

    // Set context on current span
    set_log_context(&ctx);

    // Use tracing macros
    tracing::info!("Service started");
    tracing::info!(request_id = %ctx.request_id, "Processing request");

    Ok(())
}
```

### In HTTP Handlers

```rust
use axum::{extract::Request, middleware::Next, response::Response};
use logging::{LogContext, set_log_context};

async fn logging_middleware(
    mut req: Request,
    next: Next,
) -> Response {
    // Extract or generate request ID
    let request_id = req.headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());

    // Create log context
    let ctx = LogContext::new(request_id.clone());
    
    // Set context on span
    set_log_context(&ctx);

    // Continue request
    next.run(req).await
}
```

### Required Log Fields

All logs include these fields:
- `level`: Log level (ERROR, WARN, INFO, DEBUG)
- `message`: Log message
- `timestamp`: UTC timestamp in RFC3339 format
- `service`: Service name
- `env`: Environment name
- `request_id`: Request identifier
- `trace_id`: OpenTelemetry trace ID (if tracing enabled)
- `span_id`: OpenTelemetry span ID (if tracing enabled)
- `tenant_id`: Tenant identifier (if multi-tenant)
- `user_id`: User identifier (if authenticated)

## Configuration

Set log level via `RUST_LOG` environment variable:
```bash
RUST_LOG=info,my_service=debug
```

## OpenTelemetry Integration

When an OTLP endpoint is provided, traces are automatically exported. Ensure your OTLP collector is running and accessible at the specified endpoint.

## References

- `.cursor/rules/logging-rules.mdc`
- `.cursor/rules/context-propagation-rule.mdc`

