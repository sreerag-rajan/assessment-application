//! Standardized API response envelopes for success and error responses.
//!
//! This crate provides:
//! - Success response envelope: `{ data, metadata?, message }`
//! - Error response envelope: `{ message, errorcode, error? }`
//! - Pagination metadata helpers
//! - Conversion from HTTP status codes and typed errors

use serde::{Deserialize, Serialize};

/// Success response envelope (HTTP 2xx)
///
/// All successful responses must follow this structure:
/// ```json
/// {
///   "data": {},
///   "metadata": {},
///   "message": "string"
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuccessEnvelope<T> {
    /// Primary payload (object, array, or primitive)
    pub data: T,
    /// Optional metadata (pagination, filters, sort, etc.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
    /// Human-readable standard message
    pub message: String,
}

impl<T> SuccessEnvelope<T> {
    /// Create a success envelope with data and message
    pub fn new(data: T, message: impl Into<String>) -> Self {
        Self {
            data,
            metadata: None,
            message: message.into(),
        }
    }

    /// Create a success envelope with data, message, and metadata
    pub fn with_metadata(data: T, message: impl Into<String>, metadata: Metadata) -> Self {
        Self {
            data,
            metadata: Some(metadata),
            message: message.into(),
        }
    }

    /// Create a success envelope for paginated results
    pub fn paginated(
        data: T,
        message: impl Into<String>,
        pagination: PaginationMetadata,
    ) -> Self {
        Self {
            data,
            metadata: Some(Metadata::Pagination(pagination)),
            message: message.into(),
        }
    }
}

/// Error response envelope (HTTP 4xx/5xx)
///
/// All error responses must follow this structure:
/// ```json
/// {
///   "message": "string",
///   "errorcode": "STRING",
///   "error": {}
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorEnvelope {
    /// Human-readable summary
    pub message: String,
    /// Internal stable code (e.g., INVALID_USER, NOT_FOUND, PERMISSION_DENIED)
    pub errorcode: String,
    /// Optional detail (object/string), safe for clients
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<serde_json::Value>,
}

impl ErrorEnvelope {
    /// Create an error envelope with message and error code
    pub fn new(message: impl Into<String>, errorcode: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            errorcode: errorcode.into(),
            error: None,
        }
    }

    /// Create an error envelope with message, error code, and detail
    pub fn with_detail(
        message: impl Into<String>,
        errorcode: impl Into<String>,
        error: serde_json::Value,
    ) -> Self {
        Self {
            message: message.into(),
            errorcode: errorcode.into(),
            error: Some(error),
        }
    }

    /// Create an error envelope for validation errors
    pub fn validation(
        message: impl Into<String>,
        errorcode: impl Into<String>,
        validation_errors: ValidationErrors,
    ) -> Self {
        Self {
            message: message.into(),
            errorcode: errorcode.into(),
            error: Some(serde_json::to_value(validation_errors).unwrap_or(serde_json::Value::Null)),
        }
    }
}

/// Metadata for success responses
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Metadata {
    /// Pagination metadata
    Pagination(PaginationMetadata),
    /// Custom metadata object
    Custom(serde_json::Map<String, serde_json::Value>),
}

/// Pagination metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationMetadata {
    /// Current page (for page-based pagination)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u64>,
    /// Items per page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_page: Option<u64>,
    /// Total number of items
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    /// Total number of pages
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_pages: Option<u64>,
    /// Next cursor (for cursor-based pagination)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Previous cursor (for cursor-based pagination)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev_cursor: Option<String>,
    /// Active filters (echoed back)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<serde_json::Value>,
    /// Active sort
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// Number of items in this page
    #[serde(skip_serializing_if = "Option::is_none")]
    pub returned: Option<u64>,
}

impl PaginationMetadata {
    /// Create page-based pagination metadata
    pub fn page_based(
        page: u64,
        per_page: u64,
        total: u64,
        returned: u64,
    ) -> Self {
        let total_pages = if per_page > 0 {
            Some((total + per_page - 1) / per_page)
        } else {
            Some(0)
        };

        Self {
            page: Some(page),
            per_page: Some(per_page),
            total: Some(total),
            total_pages,
            next_cursor: None,
            prev_cursor: None,
            filters: None,
            sort: None,
            returned: Some(returned),
        }
    }

    /// Create cursor-based pagination metadata
    pub fn cursor_based(
        next_cursor: Option<String>,
        prev_cursor: Option<String>,
        returned: u64,
    ) -> Self {
        Self {
            page: None,
            per_page: None,
            total: None,
            total_pages: None,
            next_cursor,
            prev_cursor,
            filters: None,
            sort: None,
            returned: Some(returned),
        }
    }
}

/// Validation errors structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationErrors {
    /// Field-level validation errors
    pub fields: Vec<FieldError>,
}

/// Field-level validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldError {
    /// Field name
    pub field: String,
    /// Error message for this field
    pub message: String,
}

impl ValidationErrors {
    /// Create empty validation errors
    pub fn new() -> Self {
        Self { fields: Vec::new() }
    }

    /// Add a field error
    pub fn add_field(&mut self, field: impl Into<String>, message: impl Into<String>) {
        self.fields.push(FieldError {
            field: field.into(),
            message: message.into(),
        });
    }

    /// Check if there are any errors
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
}

impl Default for ValidationErrors {
    fn default() -> Self {
        Self::new()
    }
}

/// Common error codes
pub mod errorcodes {
    /// Invalid user input or request
    pub const INVALID_INPUT: &str = "INVALID_INPUT";
    /// Resource not found
    pub const NOT_FOUND: &str = "NOT_FOUND";
    /// Permission denied
    pub const PERMISSION_DENIED: &str = "PERMISSION_DENIED";
    /// Unauthorized (authentication required)
    pub const UNAUTHORIZED: &str = "UNAUTHORIZED";
    /// Conflict (e.g., duplicate resource)
    pub const CONFLICT: &str = "CONFLICT";
    /// Internal server error
    pub const INTERNAL_ERROR: &str = "INTERNAL_ERROR";
    /// Service unavailable
    pub const SERVICE_UNAVAILABLE: &str = "SERVICE_UNAVAILABLE";
    /// Bad gateway
    pub const BAD_GATEWAY: &str = "BAD_GATEWAY";
    /// Request timeout
    pub const TIMEOUT: &str = "TIMEOUT";
}

/// Helper to create error envelopes from HTTP status codes
impl ErrorEnvelope {
    /// Create an error envelope from an HTTP status code
    pub fn from_status(status: http::StatusCode, message: impl Into<String>) -> Self {
        let errorcode = match status.as_u16() {
            400 => errorcodes::INVALID_INPUT,
            401 => errorcodes::UNAUTHORIZED,
            403 => errorcodes::PERMISSION_DENIED,
            404 => errorcodes::NOT_FOUND,
            409 => errorcodes::CONFLICT,
            408 => errorcodes::TIMEOUT,
            502 => errorcodes::BAD_GATEWAY,
            503 => errorcodes::SERVICE_UNAVAILABLE,
            _ => errorcodes::INTERNAL_ERROR,
        };

        Self::new(message, errorcode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_success_envelope() {
        let envelope = SuccessEnvelope::new("test data", "OK");
        assert_eq!(envelope.message, "OK");
        assert_eq!(envelope.data, "test data");
        assert!(envelope.metadata.is_none());
    }

    #[test]
    fn test_error_envelope() {
        let envelope = ErrorEnvelope::new("Not found", errorcodes::NOT_FOUND);
        assert_eq!(envelope.message, "Not found");
        assert_eq!(envelope.errorcode, errorcodes::NOT_FOUND);
        assert!(envelope.error.is_none());
    }

    #[test]
    fn test_pagination_metadata() {
        let pagination = PaginationMetadata::page_based(1, 10, 100, 10);
        assert_eq!(pagination.page, Some(1));
        assert_eq!(pagination.per_page, Some(10));
        assert_eq!(pagination.total, Some(100));
        assert_eq!(pagination.total_pages, Some(10));
        assert_eq!(pagination.returned, Some(10));
    }

    #[test]
    fn test_validation_errors() {
        let mut errors = ValidationErrors::new();
        errors.add_field("email", "Invalid email format");
        errors.add_field("password", "Password too short");

        assert!(!errors.is_empty());
        assert_eq!(errors.fields.len(), 2);
    }

    #[test]
    fn test_error_from_status() {
        let envelope = ErrorEnvelope::from_status(http::StatusCode::NOT_FOUND, "Resource not found");
        assert_eq!(envelope.errorcode, errorcodes::NOT_FOUND);
    }
}

