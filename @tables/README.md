## Tables: Documentation Index

This folder provides detailed documentation for each database table, aligned with `@concepts/schema-overview.md` and `@architecture/database-design.md`.

Each table doc includes:
- Purpose and role (pure vs integration)
- Columns (with types), defaults, and rationale
- Foreign keys and relationships
- Indexes and constraints
- Common queries: search and filter fields
- Versioning and soft-delete notes (where applicable)

Docs:
- Core content
  - `question.md`
  - `question_version.md`
  - `question_variant.md`
  - `topic.md`
  - `question_topic.md`
  - `tag.md`
  - `question_tag.md`
  - `question_attachment.md` (optional)
- Question banks
  - `question_bank.md`
  - `question_bank_version.md`
  - `question_bank_membership.md` (aka `question_bank_question`)
- Assessments
  - `assessment.md`
  - `assessment_version.md`
  - `assessment_set.md`
  - `assessment_section.md`
  - `assessment_static_item.md` (aka `assessment_question`)
- Attempts and responses
  - `attempt.md`
  - `attempt_item.md`
  - `attempt_response.md`
  - `attempt_event.md`
- Scoring/Results
  - `attempt_result_item.md`
  - `attempt_result.md`


