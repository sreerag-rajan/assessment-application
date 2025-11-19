## Table: question_variant (pure, child of version)

Purpose
- Presentation variants per `question_version` (language/script/accessibility/bandwidth). Structure must preserve response shape and option ids.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `question_version_id INT NOT NULL`
- `variant_key JSONB NOT NULL` — e.g., `{ "language": "hi-IN", "script": "Deva" }`
- `content_overrides JSONB NOT NULL` — localized labels/media; no structure changes
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `question_version_id` → `question_version(id)` ON DELETE RESTRICT

Indexes
- `idx_question_variant__question_version_id`
- Optional `GIN` on `variant_key` for lookups

Constraints
- Application-level validations ensure invariant response structure and stable option ids across variants.

Search/Filters
- By `(question_version_id)`, `variant_key` paths (language/script/accessibility).


