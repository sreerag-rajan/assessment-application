//! Event model and publishing interface for domain events.
//!
//! This crate provides:
//! - Base event structure with required fields (event_id, event_type, occurred_at, etc.)
//! - Event publisher trait for idempotent publishing
//! - Correlation and context propagation helpers
//! - Schema versioning support

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Base event structure with required fields
///
/// All domain events must include:
/// - `event_id`: Unique identifier for this event instance
/// - `event_type`: Stable string identifier (e.g., "attempt.started", "attempt.submitted")
/// - `occurred_at`: UTC timestamp when the event occurred
/// - Correlation fields: `trace_id`, `span_id`, `request_id`
/// - Multi-tenancy: `tenant_id` (when applicable)
/// - Actor/resource: `user_id` (if available), domain identifiers
/// - `schema_version`: Version of the payload schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    /// Unique identifier for this event instance
    pub event_id: Uuid,
    /// Stable string identifier (e.g., "attempt.started", "attempt.submitted")
    pub event_type: String,
    /// UTC timestamp when the event occurred
    pub occurred_at: DateTime<Utc>,
    /// Schema version (integer or semver) for payload versioning
    pub schema_version: u32,
    /// Trace ID from OpenTelemetry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    /// Span ID from OpenTelemetry
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_id: Option<String>,
    /// Request ID (stable across the request)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
    /// Tenant ID (if multi-tenant)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tenant_id: Option<String>,
    /// User ID (if authenticated)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// Event payload (domain-specific data)
    pub payload: serde_json::Value,
    /// Additional metadata (headers, routing keys, etc.)
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, String>,
}

impl Event {
    /// Create a new event with the given type and payload
    pub fn new(event_type: impl Into<String>, payload: serde_json::Value) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            event_type: event_type.into(),
            occurred_at: Utc::now(),
            schema_version: 1,
            trace_id: None,
            span_id: None,
            request_id: None,
            tenant_id: None,
            user_id: None,
            payload,
            metadata: HashMap::new(),
        }
    }

    /// Create a new event with schema version
    pub fn with_schema_version(
        event_type: impl Into<String>,
        payload: serde_json::Value,
        schema_version: u32,
    ) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            event_type: event_type.into(),
            occurred_at: Utc::now(),
            schema_version,
            trace_id: None,
            span_id: None,
            request_id: None,
            tenant_id: None,
            user_id: None,
            payload,
            metadata: HashMap::new(),
        }
    }

    /// Set correlation context (trace_id, span_id, request_id)
    pub fn with_correlation(
        mut self,
        trace_id: Option<String>,
        span_id: Option<String>,
        request_id: Option<String>,
    ) -> Self {
        self.trace_id = trace_id;
        self.span_id = span_id;
        self.request_id = request_id;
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

    /// Add metadata key-value pair
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Set domain identifiers (e.g., attempt_id, assessment_version_id)
    pub fn with_domain_id(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
}

/// Event publisher trait for idempotent publishing
///
/// Implementations should:
/// - Support idempotency keys to prevent duplicate publishing
/// - Propagate correlation context (traceparent, request_id)
/// - Handle retries and DLQ routing
/// - Emit metrics for publish latencies and failures
#[async_trait]
pub trait EventPublisher: Send + Sync {
    /// Publish an event with an optional idempotency key
    ///
    /// # Arguments
    /// * `event` - The event to publish
    /// * `idempotency_key` - Optional idempotency key for deduplication
    ///
    /// # Returns
    /// Result indicating success or failure
    async fn publish(&self, event: Event, idempotency_key: Option<String>) -> Result<(), PublishError>;

    /// Publish multiple events in a batch
    ///
    /// # Arguments
    /// * `events` - Vector of (event, optional idempotency_key) tuples
    ///
    /// # Returns
    /// Result indicating success or failure
    async fn publish_batch(
        &self,
        events: Vec<(Event, Option<String>)>,
    ) -> Result<(), PublishError> {
        // Default implementation publishes sequentially
        // Implementations can override for better performance
        for (event, idempotency_key) in events {
            self.publish(event, idempotency_key).await?;
        }
        Ok(())
    }
}

/// Error types for event publishing
#[derive(Debug, thiserror::Error)]
pub enum PublishError {
    /// Transient error (retriable)
    #[error("Transient error: {0}")]
    Transient(String),
    /// Permanent error (should not retry)
    #[error("Permanent error: {0}")]
    Permanent(String),
    /// Serialization error
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

/// Common event types
pub mod event_types {
    /// Attempt started
    pub const ATTEMPT_STARTED: &str = "attempt.started";
    /// Attempt response recorded
    pub const ATTEMPT_RESPONSE_RECORDED: &str = "attempt.response_recorded";
    /// Attempt submitted
    pub const ATTEMPT_SUBMITTED: &str = "attempt.submitted";
    /// Attempt scored
    pub const ATTEMPT_SCORED: &str = "attempt.scored";
    /// Assessment published
    pub const ASSESSMENT_PUBLISHED: &str = "assessment.published";
    /// Question bank published
    pub const QUESTION_BANK_PUBLISHED: &str = "question_bank.published";
}

/// Helper to create events with common patterns
impl Event {
    /// Create an attempt.started event
    pub fn attempt_started(attempt_id: impl Into<String>, payload: serde_json::Value) -> Self {
        Self::new(event_types::ATTEMPT_STARTED, payload)
            .with_domain_id("attempt_id", attempt_id)
    }

    /// Create an attempt.submitted event
    pub fn attempt_submitted(attempt_id: impl Into<String>, payload: serde_json::Value) -> Self {
        Self::new(event_types::ATTEMPT_SUBMITTED, payload)
            .with_domain_id("attempt_id", attempt_id)
    }

    /// Create an attempt.scored event
    pub fn attempt_scored(attempt_id: impl Into<String>, payload: serde_json::Value) -> Self {
        Self::new(event_types::ATTEMPT_SCORED, payload)
            .with_domain_id("attempt_id", attempt_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_creation() {
        let payload = serde_json::json!({"key": "value"});
        let event = Event::new("test.event", payload.clone());
        
        assert_eq!(event.event_type, "test.event");
        assert_eq!(event.payload, payload);
        assert_eq!(event.schema_version, 1);
        assert!(event.event_id != Uuid::nil());
    }

    #[test]
    fn test_event_with_correlation() {
        let payload = serde_json::json!({});
        let event = Event::new("test.event", payload)
            .with_correlation(
                Some("trace-123".to_string()),
                Some("span-456".to_string()),
                Some("req-789".to_string()),
            )
            .with_tenant_id("tenant-1".to_string())
            .with_user_id("user-1".to_string());

        assert_eq!(event.trace_id, Some("trace-123".to_string()));
        assert_eq!(event.span_id, Some("span-456".to_string()));
        assert_eq!(event.request_id, Some("req-789".to_string()));
        assert_eq!(event.tenant_id, Some("tenant-1".to_string()));
        assert_eq!(event.user_id, Some("user-1".to_string()));
    }

    #[test]
    fn test_event_with_domain_id() {
        let payload = serde_json::json!({});
        let event = Event::attempt_started("attempt-123", payload);
        
        assert_eq!(event.event_type, event_types::ATTEMPT_STARTED);
        assert_eq!(event.metadata.get("attempt_id"), Some(&"attempt-123".to_string()));
    }
}

