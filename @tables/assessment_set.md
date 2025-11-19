## Table: assessment_set (pure, child of version)

Purpose
- Named set within an assessment version; used for multiple forms/variants (e.g., Set A/B).

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `assessment_version_id INT NOT NULL`
- `set_code TEXT NOT NULL` — short stable code
- `name TEXT NOT NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `assessment_version_id` → `assessment_version(id)` ON DELETE CASCADE

Indexes
- `uniq_assessment_set__version_id__set_code` (unique)
- `idx_assessment_set__assessment_version_id`

Constraints
- Unique set codes per version.

Search/Filters
- By `assessment_version_id`, `set_code`.


