# Phase 08 — Permission Service

## Goal
Implement the Permission service (PDP) to define permissions/roles, assign permissions to users, and evaluate authorization decisions.

## Outcomes (What is achieved)
- CRUD for permissions and roles.
- Assign permissions to users.
- PDP API to evaluate user permission for an action/resource.
- Idempotent handlers and append-only audit trail for assignments.

## Definition of Done
- API to create permissions/roles; assign to users.
- Evaluate endpoint returns allow/deny with reason.
- Events emitted for changes; persisted in Postgres.

## Tasks (Checklist)
- [ ] Define schema and migrations (permissions, roles, assignments, events).
- [ ] Implement CRUD endpoints and validation.
- [ ] Implement PDP evaluation endpoint.
- [ ] Emit domain events and persist audit entities.
- [ ] Seed dev data and examples.

## Testing & Verification
- Unit tests for evaluation logic.
- Integration tests for assignments and end-to-end evaluation.

## References
- `.cursor/rules/permission-service-rule.mdc`
- `.cursor/rules/api-guidelines-rule.mdc`
- `.cursor/rules/database-design-rule.mdc`
- `.cursor/rules/events-rule.mdc`

## Time Estimate
~12 hours


