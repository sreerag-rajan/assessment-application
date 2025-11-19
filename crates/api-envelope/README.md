# api-envelope

Standardized API response envelopes for success and error responses.

## Features

- Success response envelope: `{ data, metadata?, message }`
- Error response envelope: `{ message, errorcode, error? }`
- Pagination metadata helpers (page-based and cursor-based)
- Validation error structures
- Common error codes

## Usage

### Success Responses

```rust
use api_envelope::{SuccessEnvelope, PaginationMetadata};

// Simple success response
let response = SuccessEnvelope::new(
    serde_json::json!({"id": "123", "name": "Test"}),
    "Created"
);

// Success with pagination
let pagination = PaginationMetadata::page_based(1, 10, 100, 10);
let response = SuccessEnvelope::paginated(
    vec![/* items */],
    "OK",
    pagination
);
```

### Error Responses

```rust
use api_envelope::{ErrorEnvelope, errorcodes, ValidationErrors};

// Simple error
let error = ErrorEnvelope::new(
    "Resource not found",
    errorcodes::NOT_FOUND
);

// Error with detail
let error = ErrorEnvelope::with_detail(
    "Validation failed",
    errorcodes::INVALID_INPUT,
    serde_json::json!({"field": "email", "issue": "Invalid format"})
);

// Validation errors
let mut validation_errors = ValidationErrors::new();
validation_errors.add_field("email", "Invalid email format");
validation_errors.add_field("password", "Password too short");

let error = ErrorEnvelope::validation(
    "Validation failed",
    errorcodes::INVALID_INPUT,
    validation_errors
);
```

### In Axum Handlers

```rust
use axum::{Json, response::Response};
use api_envelope::{SuccessEnvelope, ErrorEnvelope, errorcodes};
use http::StatusCode;

async fn get_item() -> Result<Json<SuccessEnvelope<Item>>, (StatusCode, Json<ErrorEnvelope>)> {
    // ... fetch item ...
    
    Ok(Json(SuccessEnvelope::new(item, "OK")))
}

async fn create_item() -> Result<(StatusCode, Json<SuccessEnvelope<Item>>), (StatusCode, Json<ErrorEnvelope>)> {
    // ... create item ...
    
    Ok((
        StatusCode::CREATED,
        Json(SuccessEnvelope::new(item, "Created"))
    ))
}

async fn handle_error() -> Result<Json<SuccessEnvelope<()>>, (StatusCode, Json<ErrorEnvelope>)> {
    Err((
        StatusCode::NOT_FOUND,
        Json(ErrorEnvelope::from_status(
            StatusCode::NOT_FOUND,
            "Resource not found"
        ))
    ))
}
```

### Common Error Codes

- `INVALID_INPUT`: Invalid user input or request
- `NOT_FOUND`: Resource not found
- `PERMISSION_DENIED`: Permission denied
- `UNAUTHORIZED`: Unauthorized (authentication required)
- `CONFLICT`: Conflict (e.g., duplicate resource)
- `INTERNAL_ERROR`: Internal server error
- `SERVICE_UNAVAILABLE`: Service unavailable
- `BAD_GATEWAY`: Bad gateway
- `TIMEOUT`: Request timeout

## Response Format

### Success (HTTP 2xx)
```json
{
  "data": {},
  "metadata": {
    "page": 1,
    "per_page": 10,
    "total": 100,
    "total_pages": 10
  },
  "message": "OK"
}
```

### Error (HTTP 4xx/5xx)
```json
{
  "message": "Resource not found",
  "errorcode": "NOT_FOUND",
  "error": {
    "fields": [
      {
        "field": "email",
        "message": "Invalid email format"
      }
    ]
  }
}
```

## References

- `.cursor/rules/api-guidelines-rule.mdc`

