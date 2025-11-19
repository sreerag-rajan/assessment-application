## Table: assessment_static_item (integration, aka assessment_question)

Purpose
- Static mapping of `question_version` entries into an `assessment_version`’s sections/sets with per-item overrides.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `assessment_version_id INT NOT NULL`
- `section_code TEXT NOT NULL`
- `set_code TEXT NULL`
- `question_version_id INT NOT NULL`
- `order_index INT NOT NULL`
- `required BOOL NOT NULL DEFAULT true`
- `marks NUMERIC NULL`
- `time_limit_seconds INT NULL`
- `explanation_reveal_override TEXT NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `assessment_version_id` → `assessment_version(id)` ON DELETE CASCADE
- `question_version_id` → `question_version(id)` ON DELETE RESTRICT

Indexes
- `idx_asi__version_id__section_code` `(assessment_version_id, section_code)`
- `uniq_asi__version__section__set__order` `(assessment_version_id, section_code, set_code, order_index)` unique
- `idx_asi__question_version_id`

Constraints
- Order uniqueness within `(version, section, set)`; only published `question_version` when publishing assessment.

Search/Filters
- By `(assessment_version_id, section_code[, set_code])` in build/render flows; by `question_version_id` for impact analysis.


