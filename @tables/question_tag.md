## Table: question_tag (integration)

Purpose
- Many-to-many mapping between `question_version` and `tag` for organization and search.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `question_version_id INT NOT NULL`
- `tag_id INT NOT NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `question_version_id` → `question_version(id)` ON DELETE RESTRICT
- `tag_id` → `tag(id)` ON DELETE RESTRICT

Indexes
- `uniq_question_tag__qv__tag` (unique `(question_version_id, tag_id)`)
- `idx_question_tag__tag_id`
- `idx_question_tag__question_version_id`

Constraints
- None beyond uniqueness of the pair for active rows.

Search/Filters
- By `tag_id` and `question_version_id`.


