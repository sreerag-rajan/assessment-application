# events

Event model and publishing interface for domain events.

## Features

- Base event structure with required fields (event_id, event_type, occurred_at, etc.)
- Event publisher trait for idempotent publishing
- Correlation and context propagation helpers
- Schema versioning support
- Common event type constants

## Usage

### Creating Events

```rust
use events::{Event, event_types};

// Basic event
let payload = serde_json::json!({
    "attempt_id": "attempt-123",
    "assessment_id": "assessment-456"
});

let event = Event::new(
    event_types::ATTEMPT_STARTED,
    payload
)
.with_correlation(
    Some("trace-123".to_string()),
    Some("span-456".to_string()),
    Some("req-789".to_string()),
)
.with_tenant_id("tenant-1".to_string())
.with_user_id("user-1".to_string())
.with_domain_id("attempt_id", "attempt-123");

// Using helper methods
let event = Event::attempt_started(
    "attempt-123",
    serde_json::json!({"assessment_id": "assessment-456"})
)
.with_tenant_id("tenant-1".to_string());
```

### Implementing EventPublisher

```rust
use events::{Event, EventPublisher, PublishError};
use async_trait::async_trait;

pub struct RabbitMQPublisher {
    // ... connection details ...
}

#[async_trait]
impl EventPublisher for RabbitMQPublisher {
    async fn publish(
        &self,
        event: Event,
        idempotency_key: Option<String>,
    ) -> Result<(), PublishError> {
        // Check idempotency key
        if let Some(ref key) = idempotency_key {
            if self.is_duplicate(key).await? {
                return Ok(()); // Already published
            }
        }

        // Serialize and publish
        let serialized = serde_json::to_vec(&event)?;
        
        // Publish to RabbitMQ with idempotency key in headers
        // ... implementation ...

        Ok(())
    }
}
```

### Publishing Events

```rust
use events::{Event, EventPublisher, event_types};

async fn start_attempt(
    publisher: &dyn EventPublisher,
    attempt_id: &str,
) -> Result<(), PublishError> {
    let event = Event::attempt_started(
        attempt_id,
        serde_json::json!({
            "assessment_id": "assessment-123",
            "started_at": chrono::Utc::now()
        })
    );

    // Publish with idempotency key
    publisher.publish(
        event,
        Some(format!("attempt_started_{}", attempt_id))
    ).await?;

    Ok(())
}
```

### Batch Publishing

```rust
use events::{Event, EventPublisher};

async fn publish_multiple(
    publisher: &dyn EventPublisher,
) -> Result<(), PublishError> {
    let events = vec![
        (Event::new("event.1", serde_json::json!({})), Some("key1".to_string())),
        (Event::new("event.2", serde_json::json!({})), Some("key2".to_string())),
    ];

    publisher.publish_batch(events).await?;
    Ok(())
}
```

## Event Structure

All events include:
- `event_id`: Unique identifier (UUID)
- `event_type`: Stable string identifier
- `occurred_at`: UTC timestamp
- `schema_version`: Schema version for payload
- `trace_id`, `span_id`, `request_id`: Correlation fields
- `tenant_id`, `user_id`: Multi-tenancy and actor fields
- `payload`: Domain-specific data (JSON)
- `metadata`: Additional metadata (headers, routing keys, etc.)

## Common Event Types

- `attempt.started`: Attempt started
- `attempt.response_recorded`: Response recorded
- `attempt.submitted`: Attempt submitted
- `attempt.scored`: Attempt scored
- `assessment.published`: Assessment published
- `question_bank.published`: Question bank published

## Idempotency

Events should be published with idempotency keys to prevent duplicates. The publisher implementation should:
1. Check if an event with the same idempotency key was already published
2. Return success if duplicate (idempotent)
3. Store idempotency keys for deduplication

## References

- `.cursor/rules/events-rule.mdc`
- `.cursor/rules/context-propagation-rule.mdc`

