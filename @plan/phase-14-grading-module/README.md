# Phase 14 — Grading Module

## Goal
Implement grading logic for attempts, including rules/policies, score calculations, and result events.

## Outcomes (What is achieved)
- Configurable grading policies (per assessment/config).
- Grade computation and storage; result events emitted.
- Metrics for grading performance and error rates.

## Definition of Done
- Deterministic grading results persisted and retrievable.
- Events emitted for grade availability.
- Observability around grading timing and failures.

## Tasks (Checklist)
- [ ] Define schema for grades and policy references.
- [ ] Implement grading engine and adapters per policy.
- [ ] Persist grades and emit result events.
- [ ] Add metrics and tracing spans around grading.

## Testing & Verification
- Unit tests for scoring rules.
- Integration tests for end-to-end grading after submit.

## References
- `.cursor/rules/logging-rules.mdc`
- `.cursor/rules/events-rule.mdc`
- `.cursor/rules/database-design-rule.mdc`
- `@concepts/assessment.md`

## Time Estimate
~12 hours


