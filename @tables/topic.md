## Table: topic (pure)

Purpose
- Canonical taxonomy of topics with optional hierarchy for question classification and reporting.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `code TEXT NOT NULL` — canonical stable key
- `name TEXT NOT NULL`
- `parent_id INT NULL` — FK self-reference
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `parent_id` → `topic(id)` ON DELETE RESTRICT

Indexes
- `uniq_topic__code_active` (partial unique on `code WHERE deleted_at IS NULL`)
- `idx_topic__parent_id`

Constraints
- Prevent cycles at application level (or via trigger if desired).

Search/Filters
- By `code`, `name` (text search), parent/children traversal for hierarchical queries.


