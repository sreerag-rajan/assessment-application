## Table: question_bank_version (pure, versioned)

Purpose
- Immutable snapshot of a bank’s metadata and membership preferences.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `question_bank_id INT NOT NULL`
- `version_number INT NOT NULL`
- `state TEXT NOT NULL CHECK (state IN ('draft','published','archived'))`
- `preferred_variant JSONB NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `question_bank_id` → `question_bank(id)` ON DELETE RESTRICT

Indexes
- `uniq_qbv__bank_id__version_number` (unique)
- `idx_question_bank_version__state`

Constraints
- Membership must reference published `question_version`.

Search/Filters
- By `state`, `question_bank_id`.


