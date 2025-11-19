## Table: attempt_result_item (pure)

Purpose
- Per-item scoring outcome (auto/manual/AI-assisted), including behavioral trait vectors and remarks.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `attempt_item_id INT NOT NULL`
- `raw_score NUMERIC NULL`
- `effective_marks NUMERIC NULL`
- `penalty_applied NUMERIC NULL`
- `trait_contributions JSONB NULL`
- `grading_method TEXT NOT NULL CHECK (grading_method IN ('auto','manual','ai_assisted'))`
- `graded_by TEXT NULL`
- `graded_at TIMESTAMPTZ NULL`
- `remarks TEXT NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `attempt_item_id` → `attempt_item(id)` ON DELETE CASCADE

Indexes
- `idx_attempt_result_item__attempt_item_id`

Constraints
- One row per `attempt_item_id` is typical; if multiple revisions needed, record in `attempt_result` revisions and update this row.

Search/Filters
- By `attempt_item_id`; by `grading_method`.


