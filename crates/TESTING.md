# Testing Guide for Common Packages

This guide explains how to test and verify the implementation of the common packages (logging, api-envelope, events).

## Quick Test Summary

✅ **All unit tests pass**: `cargo test --workspace --lib`
✅ **Code compiles**: `cargo check --workspace`
✅ **No linter errors**: Code follows Rust best practices

## Testing Levels

### 1. Unit Tests (Fastest - Run First)

Run all unit tests across all crates:

```bash
cargo test --workspace --lib
```

Expected output:
- `api-envelope`: 5 tests pass
- `events`: 3 tests pass  
- `logging`: 2 tests pass

**What this verifies:**
- Basic functionality works
- Data structures serialize/deserialize correctly
- Builder patterns work as expected
- Error handling is correct

### 2. Compilation Tests

Verify everything compiles without errors:

```bash
cargo check --workspace
```

**What this verifies:**
- All dependencies resolve correctly
- Type checking passes
- No compilation errors

### 3. Integration Testing (Manual)

#### Test Logging Crate

Create a simple test program:

```rust
// test_logging.rs
use logging::{init_logging, LogContext, set_log_context};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging (without OTLP for simple test)
    init_logging("test-service", "dev", None)?;
    
    // Create context
    let ctx = LogContext::with_new_request_id()
        .with_tenant_id("tenant-1".to_string())
        .with_user_id("user-1".to_string());
    
    // Set context
    set_log_context(&ctx);
    
    // Log some messages
    tracing::info!("Test info message");
    tracing::warn!(request_id = %ctx.request_id, "Test warning");
    tracing::error!("Test error");
    
    Ok(())
}
```

Run it:
```bash
RUST_LOG=info cargo run --bin test_logging
```

**What to verify:**
- JSON logs are output to stdout
- Logs include required fields (level, message, timestamp, etc.)
- Context is properly set

#### Test API Envelope Crate

```rust
// test_envelope.rs
use api_envelope::{SuccessEnvelope, ErrorEnvelope, errorcodes, PaginationMetadata};

fn main() {
    // Test success envelope
    let success = SuccessEnvelope::new(
        serde_json::json!({"id": "123"}),
        "Created"
    );
    println!("Success: {}", serde_json::to_string_pretty(&success).unwrap());
    
    // Test error envelope
    let error = ErrorEnvelope::new(
        "Not found",
        errorcodes::NOT_FOUND
    );
    println!("Error: {}", serde_json::to_string_pretty(&error).unwrap());
    
    // Test pagination
    let pagination = PaginationMetadata::page_based(1, 10, 100, 10);
    let paginated = SuccessEnvelope::paginated(
        vec![1, 2, 3],
        "OK",
        pagination
    );
    println!("Paginated: {}", serde_json::to_string_pretty(&paginated).unwrap());
}
```

**What to verify:**
- Envelopes serialize to correct JSON structure
- Success envelope has `data`, `message`, optional `metadata`
- Error envelope has `message`, `errorcode`, optional `error`
- Pagination metadata is correct

#### Test Events Crate

```rust
// test_events.rs
use events::{Event, event_types};

fn main() {
    let event = Event::attempt_started(
        "attempt-123",
        serde_json::json!({
            "assessment_id": "assessment-456"
        })
    )
    .with_tenant_id("tenant-1".to_string())
    .with_user_id("user-1".to_string());
    
    println!("Event: {}", serde_json::to_string_pretty(&event).unwrap());
    
    // Verify required fields
    assert!(!event.event_id.is_nil());
    assert_eq!(event.event_type, event_types::ATTEMPT_STARTED);
    assert_eq!(event.schema_version, 1);
}
```

**What to verify:**
- Events have all required fields
- UUIDs are generated
- Timestamps are set
- Correlation fields work

### 4. Docker Build Test

After fixing Dockerfiles to include `crates` directory:

```bash
docker compose build --no-cache
```

**What this verifies:**
- Crates are properly included in Docker build context
- Services can build with common packages as dependencies
- No missing file errors

### 5. Service Integration Test

Once services start using the crates:

1. **Add dependencies** to service `Cargo.toml`:
```toml
[dependencies]
logging = { path = "../../crates/logging" }
api-envelope = { path = "../../crates/api-envelope" }
events = { path = "../../crates/events" }
```

2. **Use in service code**:
```rust
use logging::{init_logging, LogContext};
use api_envelope::{SuccessEnvelope, ErrorEnvelope};

// In main()
init_logging("my-service", "dev", None)?;

// In handlers
let response = SuccessEnvelope::new(data, "OK");
```

3. **Start service**:
```bash
docker compose up assessment
```

4. **Verify**:
- Service starts without errors
- Logs are in JSON format
- API responses use correct envelope format

## Verification Checklist

- [ ] `cargo test --workspace --lib` passes
- [ ] `cargo check --workspace` passes
- [ ] `cargo build --workspace` succeeds
- [ ] Docker builds complete successfully
- [ ] Logs are structured JSON
- [ ] API responses match envelope format
- [ ] Events can be created and serialized
- [ ] No runtime errors when using crates

## Common Issues

### Docker Build Fails: "Cannot extract Cargo metadata"
**Solution**: Ensure Dockerfiles copy the `crates` directory:
```dockerfile
COPY crates crates
```

### Version Conflicts
**Solution**: Ensure all OpenTelemetry-related crates use compatible versions. The current setup uses:
- `opentelemetry = "0.23"`
- `opentelemetry_sdk = "0.23"`
- `tracing-opentelemetry = "0.23"`

### Missing Dependencies
**Solution**: Run `cargo update` to ensure all dependencies are resolved.

## Next Steps

1. ✅ Unit tests pass
2. ✅ Code compiles
3. ⏭️ Fix Dockerfiles (done)
4. ⏭️ Test Docker build
5. ⏭️ Integrate into services
6. ⏭️ Verify end-to-end functionality

## Performance Testing

For production readiness, also test:
- Logging performance under load
- Event serialization/deserialization speed
- Memory usage of envelopes
- JSON serialization size

Run benchmarks:
```bash
cargo bench --workspace
```

(Note: Requires `criterion` dev dependency)

