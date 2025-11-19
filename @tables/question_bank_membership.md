## Table: question_bank_membership (integration, aka question_bank_question)

Purpose
- Mapping of `question_bank_version` to included `question_version` entries (membership snapshot).

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `bank_version_id INT NOT NULL`
- `question_version_id INT NOT NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `bank_version_id` → `question_bank_version(id)` ON DELETE RESTRICT
- `question_version_id` → `question_version(id)` ON DELETE RESTRICT

Indexes
- `uniq_qbm__bank_version_id__question_version_id` (unique)
- `idx_qbm__bank_version_id`
- `idx_qbm__question_version_id`

Constraints
- Only published `question_version` should be allowed when publishing the bank.

Search/Filters
- By `bank_version_id` to list membership; by `question_version_id` to find banks containing a question.


