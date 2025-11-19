# Phase 10 — Question Bank

## Goal
Implement question banks for organizing questions and supporting reuse across assessments with clear ownership and optional tenancy scoping.

## Outcomes (What is achieved)
- Banks with metadata and ownership/tenant scoping.
- Linking questions to banks and listing/filtering capabilities.

## Definition of Done
- CRUD for banks with validations and access control checks.
- APIs list questions per bank with pagination.

## Tasks (Checklist)
- [ ] Define schema for banks and question-to-bank links.
- [ ] Implement CRUD and list APIs with pagination metadata.
- [ ] Enforce tenancy where enabled.

## Testing & Verification
- Unit tests for validations.
- Integration tests for listing/filtering.

## References
- `.cursor/rules/tenancy-rule.mdc`
- `.cursor/rules/api-guidelines-rule.mdc`
- `@concepts/assessment.md`

## Time Estimate
~7 hours


