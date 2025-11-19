# Phase 13 — Attempt Module

## Goal
Implement attempt lifecycle: start attempt, record responses/events append-only, submit, and finalize.

## Outcomes (What is achieved)
- Start attempt (idempotent) with delivery of specific assessment version.
- Append-only responses/events with clear state transitions.
- Submit and finalize flows with audit trail and messaging.

## Definition of Done
- Idempotent endpoints for start/submit.
- Events emitted for each transition; persisted for audit.
- Deterministic behavior recorded (variant keys).

## Tasks (Checklist)
- [ ] Define schema for attempts, responses, events.
- [ ] Implement start, record-response, submit, finalize endpoints.
- [ ] Ensure idempotency keys and deduplication handling.
- [ ] Emit events to RabbitMQ with DLQ handling.

## Testing & Verification
- Unit tests for transitions and invariants.
- Integration/e2e tests for full attempt flow.

## References
- `.cursor/rules/events-rule.mdc`
- `.cursor/rules/api-guidelines-rule.mdc`
- `.cursor/rules/logging-rules.mdc`
- `@concepts/assessment.md` (attempt invariants)

## Time Estimate
~14 hours


