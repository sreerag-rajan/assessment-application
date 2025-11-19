## Table: question_topic (integration)

Purpose
- Many-to-many mapping between `question_version` and `topic` for selection and reporting.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `question_version_id INT NOT NULL`
- `topic_id INT NOT NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `question_version_id` → `question_version(id)` ON DELETE RESTRICT
- `topic_id` → `topic(id)` ON DELETE RESTRICT

Indexes
- `uniq_question_topic__qv__topic` (unique `(question_version_id, topic_id)`)
- `idx_question_topic__topic_id`
- `idx_question_topic__question_version_id`

Constraints
- Only published `question_version` should be used for delivery-time selection (authoring may allow draft associations).

Search/Filters
- By `topic_id` to fetch items for dynamic selection; by `question_version_id` for authoring views.


