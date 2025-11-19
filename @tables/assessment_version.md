## Table: assessment_version (pure, versioned)

Purpose
- Immutable delivery blueprint for an assessment (kind, delivery model, policies, sets/sections).

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `assessment_id INT NOT NULL`
- `version_number INT NOT NULL`
- `state TEXT NOT NULL CHECK (state IN ('draft','ready_for_review','published','archived'))`
- `assessment_kind TEXT NOT NULL CHECK (assessment_kind IN ('graded','survey','behavioral'))`
- `delivery_model TEXT NOT NULL CHECK (delivery_model IN ('static','dynamic','hybrid'))`
- `total_max_marks NUMERIC NULL`
- `pass_marks NUMERIC NULL`
- `shuffle_questions BOOL NOT NULL DEFAULT false`
- `shuffle_options BOOL NOT NULL DEFAULT false`
- `result_release_policy TEXT NULL`
- `variant_preferences JSONB NULL`
- `policy JSONB NULL` — negative marking, partial credit, etc.
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `assessment_id` → `assessment(id)` ON DELETE RESTRICT

Indexes
- `uniq_assessment_version__assessment_id__version_number` (unique)
- `idx_assessment_version__state`
- `idx_assessment_version__delivery_model`

Constraints
- Children (sets/sections/static items) must reference this version id.

Search/Filters
- By `state`, `delivery_model`, `assessment_id`.


