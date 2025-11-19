## Table: tag (pure)

Purpose
- Curated freeform labels to aid organization and search across entities. Can be global or tenant-scoped.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `tenant_id TEXT NULL`
- `name TEXT NOT NULL`
- `kind TEXT NULL` — optional categorization
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- None.

Indexes
- Unique per tenant: `UNIQUE(tenant_id, name) WHERE deleted_at IS NULL`; single-tenant: `UNIQUE(name) WHERE deleted_at IS NULL`.
- `idx_tag__tenant_id`

Constraints
- Keep a curated vocabulary to avoid explosion of near-duplicates.

Search/Filters
- By `name`, `tenant_id`.


