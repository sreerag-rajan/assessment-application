# Phase 11 — Assessment Management (Sets, Sections, Configs)

## Goal
Implement basic assessment authoring/management: create assessments, sets, sections, and configurations.

## Outcomes (What is achieved)
- Assessment entities with structured sets/sections.
- Configuration for timing, scoring policies, and delivery metadata.
- Versioning consistent with invariants; published assessments immutable.

## Definition of Done
- CRUD for assessments in draft; publish workflow; immutable versions.
- APIs to manage sets and sections.
- Config validated and stored with version.

## Tasks (Checklist)
- [ ] Define schema for assessments, sets, sections, versions.
- [ ] Implement draft CRUD and publish flow with validation.
- [ ] Enforce immutability post-publish.
- [ ] Expose listing and retrieval by version.

## Testing & Verification
- Unit tests for structure and publish rules.
- Integration tests for authoring flows.

## References
- `@concepts/assessment.md` (invariants)
- `.cursor/rules/database-design-rule.mdc`
- `.cursor/rules/db-and-migrations-rule.mdc`
- `.cursor/rules/api-guidelines-rule.mdc`

## Time Estimate
~12 hours


