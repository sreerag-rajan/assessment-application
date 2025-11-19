## Table: question_attachment (pure, optional)

Purpose
- Attach media files to a question version with metadata for rendering and review UX.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `question_version_id INT NOT NULL`
- `file_uri TEXT NOT NULL` — storage reference
- `mime TEXT NOT NULL`
- `size_bytes BIGINT NULL`
- `hash TEXT NULL` — content hash for dedup
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `question_version_id` → `question_version(id)` ON DELETE RESTRICT

Indexes
- `idx_question_attachment__question_version_id`

Constraints
- Validate MIME and size in application; can add CHECKs if static rules exist.

Search/Filters
- By `question_version_id`, `mime`.


