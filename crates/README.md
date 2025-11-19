# Common Packages

Shared crates for logging, API envelopes, and events to be used across all services.

## Crates

### [logging](logging/)
Structured JSON logging with OpenTelemetry tracing integration.

**Features:**
- Structured JSON logs with correlation IDs
- OpenTelemetry tracing setup and export
- Context propagation helpers

**Usage:**
```rust
use logging::{init_logging, LogContext};

init_logging("service-name", "dev", Some("http://localhost:4317"))?;
```

### [api-envelope](api-envelope/)
Standardized API response envelopes for success and error responses.

**Features:**
- Success envelope: `{ data, metadata?, message }`
- Error envelope: `{ message, errorcode, error? }`
- Pagination metadata helpers

**Usage:**
```rust
use api_envelope::{SuccessEnvelope, ErrorEnvelope, errorcodes};

let success = SuccessEnvelope::new(data, "OK");
let error = ErrorEnvelope::new("Not found", errorcodes::NOT_FOUND);
```

### [events](events/)
Event model and publishing interface for domain events.

**Features:**
- Base event structure with required fields
- Event publisher trait for idempotent publishing
- Correlation and context propagation
- Schema versioning support

**Usage:**
```rust
use events::{Event, EventPublisher, event_types};

let event = Event::attempt_started("attempt-123", payload);
publisher.publish(event, Some("idempotency-key")).await?;
```

## Adding to a Service

Add dependencies to your service's `Cargo.toml`:

```toml
[dependencies]
logging = { path = "../../crates/logging" }
api-envelope = { path = "../../crates/api-envelope" }
events = { path = "../../crates/events" }
```

## Examples

See individual crate README files for detailed usage examples.

## References

- `.cursor/rules/logging-rules.mdc`
- `.cursor/rules/api-guidelines-rule.mdc`
- `.cursor/rules/events-rule.mdc`
- `.cursor/rules/context-propagation-rule.mdc`

