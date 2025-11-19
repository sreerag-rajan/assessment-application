## Table: attempt_event (pure, high-volume)

Purpose
- Event log for attempt lifecycle and interactions for auditability and reconstruction.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `attempt_id INT NOT NULL`
- `event_type TEXT NOT NULL`
- `event_timestamp TIMESTAMPTZ NOT NULL`
- `context JSONB NOT NULL` — may include `attempt_item_id`, diffs, device/ip
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `attempt_id` → `attempt(id)` ON DELETE CASCADE

Indexes
- `idx_attempt_event__attempt_id__event_timestamp`
- `idx_attempt_event__event_type`

Constraints
- None beyond event taxonomy; consider retention/archival policies.

Search/Filters
- By `attempt_id` and time; by `event_type`.


