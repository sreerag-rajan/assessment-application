## Table: question (pure)

Purpose
- Header/identity for questions. Owns the lifecycle root; versions hold immutable content used for delivery.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL` — stable external id
- `tenant_id TEXT NULL` — tenant scope when multi-tenant
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`
- Optional convenience:
  - `current_version_number INT NULL` — convenience pointer; not required for integrity
  - `current_version_uuid UUID NULL` — cache of active/published version for quick reads

Foreign Keys
- None mandatory (versions reference this table).

Indexes
- `uniq_question__uuid_active` (partial unique on `uuid WHERE deleted_at IS NULL`)
- `idx_question__tenant_id` (when multi-tenant)

Constraints
- None beyond base columns.

Search/Filters
- By `uuid`, `tenant_id`, and `deleted_at IS NULL`.

Versioning notes
- Do not store authoring content here. Publish creates a row in `question_version`. The `current_version_*` fields are denormalized conveniences that can be updated on publish if desired. Integrity relies on `question_version`, not these pointers.


