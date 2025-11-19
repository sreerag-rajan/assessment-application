## Table: attempt_result (pure, aggregate)

Purpose
- Aggregated scoring/grading outcome for an attempt: per-section totals, overall total, state, release policy snapshot, and revisions.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `attempt_id INT NOT NULL`
- `per_section JSONB NOT NULL` — e.g., `[{"section_code":"core","score":50}]`
- `total_score NUMERIC NULL`
- `pass_fail TEXT NULL CHECK (pass_fail IN ('pass','fail'))`
- `state TEXT NOT NULL CHECK (state IN ('pending','auto_scored','needs_review','reviewed','finalized','released'))`
- `result_release_policy_snapshot TEXT NULL`
- `result_revisions JSONB NOT NULL DEFAULT '[]'::jsonb` — revisions with reason/who/when
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `attempt_id` → `attempt(id)` ON DELETE CASCADE

Indexes
- `idx_attempt_result__attempt_id`
- `idx_attempt_result__state`

Constraints
- At most one active row per attempt; updates reflect re-scoring with appended `result_revisions`.

Search/Filters
- By `attempt_id`, `state`, and time ranges.


