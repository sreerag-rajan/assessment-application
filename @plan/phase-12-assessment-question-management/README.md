# Phase 12 — Assessment Question Management

## Goal
Associate questions with assessments/sections, including variant selection, ordering, and deterministic resolution for delivery.

## Outcomes (What is achieved)
- APIs to add/remove questions to sections with ordering.
- Deterministic variant resolution strategy recorded for audit.

## Definition of Done
- Associations persisted and retrievable by version.
- Variant resolution recorded during publish for determinism.

## Tasks (Checklist)
- [ ] Define schema for assessment-section-question links.
- [ ] Implement APIs for association and ordering.
- [ ] Integrate variant resolution logic and record decisions.

## Testing & Verification
- Unit tests for ordering and constraints.
- Integration tests for publish-time resolution recording.

## References
- `@concepts/assessment.md` (variant determinism)
- `.cursor/rules/events-rule.mdc`
- `.cursor/rules/database-design-rule.mdc`

## Time Estimate
~10 hours


