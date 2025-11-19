## Table: assessment (pure)

Purpose
- Header/identity for assessments. Versions freeze delivery blueprint for attempts.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `tenant_id TEXT NULL`
- `title TEXT NOT NULL`
- `description TEXT NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`
- Optional denorm:
  - `current_version_number INT NULL`
  - `current_version_uuid UUID NULL`

Foreign Keys
- None mandatory (versions reference this table).

Indexes
- `uniq_assessment__uuid_active`
- `idx_assessment__tenant_id`

Constraints
- None beyond base columns.

Search/Filters
- By `tenant_id`, `title` (text), active rows.


