# Phase 07 — Service Standardization (DB, Queue, Events)

## Goal
Establish standardized patterns across services for Postgres connections, RabbitMQ connections, event publishing/consumption, and error handling.

## Outcomes (What is achieved)
- Common initialization sequence and configuration schema across services.
- Connection pooling, retry/backoff, and idempotent message handling patterns.
- Shared middlewares for context propagation (tenant/user/request/trace).

## Definition of Done
- Permission and Assessment both adopt the common patterns.
- Health and readiness checks validate external dependencies.
- Observability spans and metrics emitted consistently.

## Tasks (Checklist)
- [ ] Define configuration schema and env var strategy.
- [ ] Create DB module with migrations strategy and health checks.
- [ ] Create queue module with consumer/publisher and idempotency.
- [ ] Apply in Permission service; validate; replicate in Assessment.

## Testing & Verification
- Connection health verified at startup and via `/readyz`.
- Publish/consume flow tested with DLQ behavior.

## References
- `.cursor/rules/database-design-rule.mdc`
- `.cursor/rules/db-and-migrations-rule.mdc`
- `.cursor/rules/events-rule.mdc`
- `.cursor/rules/context-propagation-rule.mdc`
- `.cursor/rules/tenancy-rule.mdc`

## Time Estimate
~8 hours


