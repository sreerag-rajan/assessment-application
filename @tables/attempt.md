## Table: attempt (pure)

Purpose
- Links a participant to an `assessment_version` and tracks lifecycle state/timestamps.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `assessment_version_id INT NOT NULL`
- `participant_id TEXT NOT NULL`
- `attempt_kind TEXT NOT NULL CHECK (attempt_kind IN ('live','preview','demo'))` — differentiates real deliveries vs previews/demos
- `attempt_number INT NOT NULL`
- `state TEXT NOT NULL CHECK (state IN ('created','in_progress','paused','submitted','graded','finalized','abandoned','expired','invalidated'))`
- `set_code TEXT NULL`
- `variant_preferences_snapshot JSONB NULL`
- `started_at TIMESTAMPTZ NULL`
- `submitted_at TIMESTAMPTZ NULL`
- `ended_at TIMESTAMPTZ NULL`
- `last_activity_at TIMESTAMPTZ NULL`
- `tenant_id TEXT NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `assessment_version_id` → `assessment_version(id)` ON DELETE RESTRICT

Indexes
- `uniq_attempt__av__participant__num` (unique `(assessment_version_id, participant_id, attempt_number)`)
- `idx_attempt__attempt_kind`
- `idx_attempt__participant_id`
- `idx_attempt__assessment_version_id`
- `idx_attempt__state`

Constraints
- Application enforces max attempts per assessment/policy.
- Preview/demos:
  - `attempt_kind='preview'|'demo'` do not count toward reattempt limits.
  - May target draft `assessment_version.state` (allowed for previews); `live` attempts must use `published`.
  - Excluded from official reporting by default (query filters).

Search/Filters
- By participant, assessment version, state, time bounds.

Storage/Retention for previews
- Responses for `preview` may be:
  - not persisted (frontend-only) for ephemeral UX, or
  - persisted in `attempt_response` with `attempt_kind='preview'` for shareable review flows.
- Recommend TTL/cleanup policy for preview attempts/events if persisted.


