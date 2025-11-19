## Table: attempt_response (pure)

Purpose
- Stores response payloads for attempt items with versioning to support change history or final-only policy.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `attempt_item_id INT NOT NULL`
- `response_version INT NOT NULL`
- `response_payload JSONB NOT NULL`
- `response_timestamp TIMESTAMPTZ NOT NULL`
- `is_final BOOL NOT NULL DEFAULT false`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `attempt_item_id` → `attempt_item(id)` ON DELETE CASCADE

Indexes
- `uniq_attempt_response__item__version` (unique)
- `idx_attempt_response__item__is_final` (partial where `is_final = true`)

Constraints
- Policy determines whether to store all versions or final-only. Enforce monotonic `response_version` per item.

Search/Filters
- By `attempt_item_id`, `is_final`.

Preview policy notes
- For `attempt_kind='preview'` attempts, storing responses is optional. If stored, they should be excluded from official analytics by default (filter via parent `attempt.attempt_kind`).
- Frontend-only preview can skip creating `attempt_response` rows entirely; scoring can occur client-side or via stateless endpoint without persistence.


