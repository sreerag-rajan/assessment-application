## Table: question_bank (pure)

Purpose
- Logical container for curated sets of questions. Versions snapshot membership.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `tenant_id TEXT NULL`
- `name TEXT NOT NULL`
- `description TEXT NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- None.

Indexes
- Partial unique on `(uuid) WHERE deleted_at IS NULL`
- `idx_question_bank__tenant_id`

Constraints
- None beyond base columns.

Search/Filters
- By `tenant_id`, `name` (text), active (`deleted_at IS NULL`).


