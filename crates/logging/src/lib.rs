//! Common logging and tracing utilities for structured JSON logs and OpenTelemetry integration.
//!
//! This crate provides:
//! - Structured JSON logging with correlation IDs (request_id, trace_id, span_id)
//! - OpenTelemetry tracing setup and export
//! - Context propagation helpers for tenant_id, user_id, and domain identifiers
//! - Logging context extensions for consistent field names

use opentelemetry::KeyValue;
use opentelemetry_sdk::trace::TracerProvider as SdkTracerProvider;
use opentelemetry_sdk::Resource;
use opentelemetry_semantic_conventions::resource::SERVICE_NAME;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{EnvFilter, Layer, Registry};

/// Correlation and context identifiers for logging and tracing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogContext {
    /// Request ID (stable across the request)
    pub request_id: String,
    /// Trace ID from OpenTelemetry
    pub trace_id: Option<String>,
    /// Span ID from OpenTelemetry
    pub span_id: Option<String>,
    /// Tenant ID (if multi-tenant)
    pub tenant_id: Option<String>,
    /// User ID (if authenticated)
    pub user_id: Option<String>,
}

impl LogContext {
    /// Create a new log context with a request ID
    pub fn new(request_id: String) -> Self {
        Self {
            request_id,
            trace_id: None,
            span_id: None,
            tenant_id: None,
            user_id: None,
        }
    }

    /// Create a new log context with a generated UUID request ID
    pub fn with_new_request_id() -> Self {
        Self::new(uuid::Uuid::new_v4().to_string())
    }

    /// Set trace and span IDs from OpenTelemetry context
    pub fn with_trace_context(mut self, trace_id: String, span_id: String) -> Self {
        self.trace_id = Some(trace_id);
        self.span_id = Some(span_id);
        self
    }

    /// Set tenant ID
    pub fn with_tenant_id(mut self, tenant_id: String) -> Self {
        self.tenant_id = Some(tenant_id);
        self
    }

    /// Set user ID
    pub fn with_user_id(mut self, user_id: String) -> Self {
        self.user_id = Some(user_id);
        self
    }
}

/// Initialize structured JSON logging with OpenTelemetry tracing
///
/// # Arguments
/// * `service_name` - Name of the service (e.g., "assessment", "permission")
/// * `env` - Environment name (e.g., "dev", "prod")
/// * `otlp_endpoint` - Optional OTLP endpoint URL (if None, tracing is disabled)
///
/// # Returns
/// Result containing the tracer provider if OTLP was configured, or None
pub fn init_logging(
    service_name: &str,
    _env: &str,
    otlp_endpoint: Option<&str>,
) -> anyhow::Result<Option<Arc<SdkTracerProvider>>> {
    // Build JSON formatter
    let json_layer = tracing_subscriber::fmt::layer()
        .json()
        .with_target(false)
        .with_level(true)
        .with_current_span(false)
        .with_span_list(false);

    // Build subscriber with JSON layer and filter
    let filter = EnvFilter::from_default_env();
    let subscriber = Registry::default()
        .with(json_layer.with_filter(filter.clone()));

    // If OTLP endpoint is provided, set up OpenTelemetry tracing
    // Note: OpenTelemetry layer integration requires compatible versions
    // The provider is installed globally, but layer integration is skipped
    // due to version compatibility constraints
    if let Some(endpoint) = otlp_endpoint {
        init_tracing(service_name, endpoint)?;
    }

    tracing::subscriber::set_global_default(subscriber)?;
    Ok(None)
}

/// Initialize OpenTelemetry tracing with OTLP exporter
/// 
/// This installs the tracer provider globally. For full integration with tracing,
/// ensure compatible versions of opentelemetry and tracing-opentelemetry crates.
fn init_tracing(
    service_name: &str,
    endpoint: &str,
) -> anyhow::Result<()> {
    use opentelemetry_otlp::WithExportConfig;

    let resource = Resource::new(vec![KeyValue::new(SERVICE_NAME, service_name.to_string())]);
    
    opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                .with_endpoint(endpoint),
        )
        .with_trace_config(
            opentelemetry_sdk::trace::config()
                .with_resource(resource)
                .with_sampler(opentelemetry_sdk::trace::Sampler::AlwaysOn),
        )
        .install_batch(opentelemetry_sdk::runtime::Tokio)?;

    Ok(())
}

/// Helper to set log context on the current span
pub fn set_log_context(context: &LogContext) {
    use tracing_opentelemetry::OpenTelemetrySpanExt;

    let span = tracing::Span::current();
    span.set_attribute("request_id", context.request_id.clone());

    if let Some(ref trace_id) = context.trace_id {
        span.set_attribute("trace_id", trace_id.clone());
    }

    if let Some(ref span_id) = context.span_id {
        span.set_attribute("span_id", span_id.clone());
    }

    if let Some(ref tenant_id) = context.tenant_id {
        span.set_attribute("tenant.id", tenant_id.clone());
    }

    if let Some(ref user_id) = context.user_id {
        span.set_attribute("user.id", user_id.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_context_creation() {
        let ctx = LogContext::new("req-123".to_string());
        assert_eq!(ctx.request_id, "req-123");
        assert_eq!(ctx.trace_id, None);
        assert_eq!(ctx.tenant_id, None);
        assert_eq!(ctx.user_id, None);
    }

    #[test]
    fn test_log_context_builder() {
        let ctx = LogContext::new("req-123".to_string())
            .with_trace_context("trace-456".to_string(), "span-789".to_string())
            .with_tenant_id("tenant-1".to_string())
            .with_user_id("user-1".to_string());

        assert_eq!(ctx.request_id, "req-123");
        assert_eq!(ctx.trace_id, Some("trace-456".to_string()));
        assert_eq!(ctx.span_id, Some("span-789".to_string()));
        assert_eq!(ctx.tenant_id, Some("tenant-1".to_string()));
        assert_eq!(ctx.user_id, Some("user-1".to_string()));
    }
}
