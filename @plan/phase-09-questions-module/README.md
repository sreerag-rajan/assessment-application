# Phase 09 — Questions Module

## Goal
Implement question authoring and storage with versioning and immutability once published, aligned with product invariants.

## Outcomes (What is achieved)
- Question entities with versioning and lifecycle (draft → published).
- Storage of question content and metadata with auditability.
- Events produced on publish with recorded variant keys for audit.

## Definition of Done
- APIs to create/update draft; publish to immutable version.
- Fetch question by version; audit trail available.
- Validation at boundaries; invariants enforced in DB.

## Tasks (Checklist)
- [ ] Define schema for question drafts and versions.
- [ ] Implement draft CRUD and publish workflow.
- [ ] Enforce immutability post-publish.
- [ ] Emit events and record variant keys on publish.

## Testing & Verification
- Unit tests for lifecycle transitions and validation.
- Integration tests for publish and retrieval by version.

## References
- `@concepts/assessment.md` (versioning invariants)
- `.cursor/rules/database-design-rule.mdc`
- `.cursor/rules/db-and-migrations-rule.mdc`
- `.cursor/rules/events-rule.mdc`

## Time Estimate
~10 hours


