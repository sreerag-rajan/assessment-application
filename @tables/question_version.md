## Table: question_version (pure, versioned)

Purpose
- Immutable snapshot of a question’s content and metadata used by delivery and selection. Authoring creates drafts; publishing increments `version_number`.

Columns
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE WHERE deleted_at IS NULL`
- `question_id INT NOT NULL` — FK to `question(id)`
- `version_number INT NOT NULL`
- `state TEXT NOT NULL CHECK (state IN ('draft','ready_for_review','published','archived'))`
- `tenant_scope TEXT NOT NULL CHECK (tenant_scope IN ('global','tenant'))`
- `difficulty INT NULL`
- `type TEXT NOT NULL` — question type identifier
- `content JSONB NOT NULL` — stem/options/attachments references; sanitized
- `published_at TIMESTAMPTZ NULL`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Foreign Keys
- `question_id` → `question(id)` ON DELETE RESTRICT

Indexes
- `uniq_question_version__question_id__version_number` (unique)
- `idx_question_version__state`
- `idx_question_version__difficulty`
- Optional: `idx_question_version__tenant_scope__difficulty`
- Full-text (optional): `GIN` on generated `tsvector` from `content`

Constraints
- Version numbers are per `question_id`.
- Only published versions should be referenced by delivery artifacts (banks, assessments, attempts).

Search/Filters
- By `state`, `difficulty`, type; full-text across content for authoring/search tools.

Versioning notes
- Publishing writes a new row with incremented `version_number` and sets `state='published'`, `published_at=now()`. Associations in delivery contexts must reference `question_version.id/uuid` to ensure immutability. Older versions remain for audit.


