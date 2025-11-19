## Table: assessment_section (pure, child of version)

Purpose
- Sections/parts within an assessment version. Can be static or dynamic (constraints in JSONB).

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `assessment_version_id INT NOT NULL`
- `section_code TEXT NOT NULL`
- `name TEXT NOT NULL`
- `description TEXT NULL`
- `duration_minutes INT NULL`
- `question_limit INT NULL`
- `must_answer_at_least INT NULL`
- `must_answer_at_most INT NULL`
- `default_marks NUMERIC NULL`
- `shuffle_questions_override BOOL NULL`
- `shuffle_options_override BOOL NULL`
- `dynamic_config JSONB NULL` — mode, constraints, progression
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `assessment_version_id` → `assessment_version(id)` ON DELETE CASCADE

Indexes
- `uniq_assessment_section__version_id__section_code` (unique)
- `idx_assessment_section__assessment_version_id`

Constraints
- At least one of `question_limit` or dynamic constraints should guide selection/presentation.

Search/Filters
- By `assessment_version_id`, `section_code`.


