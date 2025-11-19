## Table: attempt_item (pure)

Purpose
- Snapshot of delivered items within an attempt, including resolved variant and effective marks.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `attempt_id INT NOT NULL`
- `assessment_version_id INT NOT NULL`
- `section_code TEXT NOT NULL`
- `set_code TEXT NULL`
- `question_version_id INT NOT NULL`
- `variant_key JSONB NULL`
- `sequence INT NOT NULL`
- `presented_at TIMESTAMPTZ NULL`
- `first_interaction_at TIMESTAMPTZ NULL`
- `answered_at TIMESTAMPTZ NULL`
- `effective_marks NUMERIC NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `attempt_id` → `attempt(id)` ON DELETE CASCADE
- `assessment_version_id` → `assessment_version(id)` ON DELETE RESTRICT
- `question_version_id` → `question_version(id)` ON DELETE RESTRICT

Indexes
- `uniq_attempt_item__attempt__sequence` (unique)
- `idx_attempt_item__attempt_id`
- `idx_attempt_item__question_version_id`

Constraints
- Sequence is 1-based order of presentation within the attempt.

Search/Filters
- By `attempt_id` for rendering/review; by `question_version_id` for audit/impact.


