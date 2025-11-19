## Concept: Schema Overview (Postgres)

This document outlines the relational schema aligned with the domain concepts. All tables include the standard base columns defined in `@architecture/database-design.md`:
- `id INT PRIMARY KEY`
- `uuid UUID UNIQUE (partial unique where deleted_at IS NULL)`
- `meta JSONB NOT NULL DEFAULT '{}'::jsonb`
- `created_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `updated_at TIMESTAMPTZ NOT NULL DEFAULT now()`
- `deleted_at TIMESTAMPTZ NULL`

Optional: `tenant_id TEXT NULL` where multi-tenancy applies.

---

### Questions and Taxonomy
Purpose: Authoring, versioning, tagging, topics, variants.

Tables:
- `question`
  - Identity/ownership; minimal header for the version stream.
  - Columns: `tenant_id?`
  - Indexes: `(tenant_id)`; partial unique on `uuid WHERE deleted_at IS NULL`.

- `question_version`
  - Immutable snapshot used by delivery and banks.
  - Columns (selected): `question_id INT FK`, `version_number INT`, `type TEXT`, `state TEXT CHECK (state IN ('draft','ready_for_review','published','archived'))`, `difficulty INT`, `content JSONB` (stem, options, etc.), `tenant_scope TEXT CHECK (tenant_scope IN ('global','tenant'))`, `published_at TIMESTAMPTZ NULL`
  - Uniques/Indexes: `UNIQUE(question_id, version_number)`, `idx_question_version__state`, `idx_question_version__difficulty`, optional `(tenant_scope, difficulty)`.
  - Search: `tsvector` (generated) over stem/options for full-text; GIN index.

- `question_variant`
  - Presentation override per version (language/script/accessibility/bandwidth).
  - Columns: `question_version_id INT FK`, `variant_key JSONB`, `content_overrides JSONB`
  - Indexes: `idx_question_variant__question_version_id`

- `topic`
  - Canonical taxonomy with optional hierarchy.
  - Columns: `code TEXT UNIQUE`, `name TEXT`, `parent_id INT FK topic`
  - Indexes: `(code) UNIQUE`, `(parent_id)`.

- `question_topic`
  - Many-to-many `question_version` ↔ `topic`.
  - Columns: `question_version_id INT FK`, `topic_id INT FK`
  - Unique: `UNIQUE(question_version_id, topic_id)`.
  - Indexes: `(topic_id)`, `(question_version_id)`.

- `tag`
  - Freeform labels (small curated vocab); scope can be global or tenant-specific.
  - Columns: `name TEXT`, `kind TEXT NULL` (optional categorization), `tenant_id?`
  - Unique: `(tenant_id, name) WHERE deleted_at IS NULL` (or `(name)` when single-tenant).

- `question_tag`
  - Many-to-many `question_version` ↔ `tag`.
  - Unique: `UNIQUE(question_version_id, tag_id)`.
  - Indexes: `(tag_id)`, `(question_version_id)`.

- `question_attachment` (optional)
  - Columns: `question_version_id INT FK`, `file_uri TEXT`, `mime TEXT`, `size_bytes BIGINT`, `hash TEXT`
  - Indexes: `(question_version_id)`.

Notes:
- Authoring state lives on `question_version`. Delivery references `question_version.uuid`.
- Prefer join tables for topics/tags; avoid storing arrays in JSONB for these relations.

---

### Question Banks
Purpose: Curate reusable collections of published question versions.

Tables:
- `question_bank`
  - Columns: `tenant_id?`, `name TEXT`, `description TEXT`
  - Indexes: `(tenant_id)`, partial unique on `uuid WHERE deleted_at IS NULL`.

- `question_bank_version`
  - Immutable snapshot of membership and metadata.
  - Columns: `question_bank_id INT FK`, `version_number INT`, `state TEXT CHECK (state IN ('draft','published','archived'))`, `preferred_variant JSONB NULL`
  - Unique: `UNIQUE(question_bank_id, version_number)`.
  - Indexes: `idx_question_bank_version__state`.

- `question_bank_membership`
  - Columns: `bank_version_id INT FK`, `question_version_id INT FK`
  - Unique: `UNIQUE(bank_version_id, question_version_id)`.
  - Indexes: `(bank_version_id)`, `(question_version_id)`.
  - Also known as: integration table `question_bank_question` (scoped to versions).

---

### Assessments
Purpose: Configure delivery blueprint; static and dynamic sourcing; sets and sections; publish immutable versions.

Tables:
- `assessment`
  - Columns: `tenant_id?`, `title TEXT`, `description TEXT`
  - Classification fields can live on version to freeze at publish time.

- `assessment_version`
  - Immutable blueprint for delivery.
  - Columns (selected): `assessment_id INT FK`, `version_number INT`, `state TEXT CHECK (state IN ('draft','ready_for_review','published','archived'))`, `assessment_kind TEXT CHECK (assessment_kind IN ('graded','survey','behavioral'))`, `delivery_model TEXT CHECK (delivery_model IN ('static','dynamic','hybrid'))`, `total_max_marks NUMERIC NULL`, `pass_marks NUMERIC NULL`, `shuffle_questions BOOL DEFAULT false`, `shuffle_options BOOL DEFAULT false`, `result_release_policy TEXT`, `variant_preferences JSONB NULL`, `policy JSONB NULL` (negative marking, partial credit, etc.)
  - Unique: `UNIQUE(assessment_id, version_number)`.
  - Indexes: `idx_assessment_version__state`, `idx_assessment_version__delivery_model`.

- `assessment_set`
  - Columns: `assessment_version_id INT FK`, `set_code TEXT`, `name TEXT`
  - Unique: `UNIQUE(assessment_version_id, set_code)`.
  - Indexes: `(assessment_version_id)`.

- `assessment_section`
  - Columns: `assessment_version_id INT FK`, `section_code TEXT`, `name TEXT`, `description TEXT NULL`, `duration_minutes INT NULL`, `question_limit INT NULL`, `must_answer_at_least INT NULL`, `must_answer_at_most INT NULL`, `default_marks NUMERIC NULL`, `shuffle_questions_override BOOL NULL`, `shuffle_options_override BOOL NULL`, `dynamic_config JSONB NULL` (mode, constraints, progression, uniqueness)
  - Unique: `UNIQUE(assessment_version_id, section_code)`.
  - Indexes: `(assessment_version_id)`.

- `assessment_static_item`
  - Static mapping entries (applies to static/hybrid sections).
  - Columns: `assessment_version_id INT FK`, `section_code TEXT`, `set_code TEXT NULL`, `question_version_id INT FK`, `order_index INT`, `required BOOL NOT NULL DEFAULT true`, `marks NUMERIC NULL`, `time_limit_seconds INT NULL`, `explanation_reveal_override TEXT NULL`
  - Indexes: `(assessment_version_id, section_code)`, `(assessment_version_id, section_code, set_code, order_index)` unique if required.
  - Also known as: integration table `assessment_question` (scoped to versions).

Notes:
- Dynamic sections encode selection rules in `dynamic_config` and are realized at attempt-time as `attempt_item` rows.

---

### Attempts and Responses
Purpose: Tie participant to a published assessment version; snapshot delivered items; capture responses and events.

Tables:
- `attempt`
  - Columns: `assessment_version_id INT FK`, `participant_id TEXT`, `attempt_kind TEXT CHECK (attempt_kind IN ('live','preview','demo'))`, `attempt_number INT`, `state TEXT CHECK (state IN ('created','in_progress','paused','submitted','graded','finalized','abandoned','expired','invalidated'))`, `set_code TEXT NULL`, `variant_preferences_snapshot JSONB NULL`, `started_at TIMESTAMPTZ NULL`, `submitted_at TIMESTAMPTZ NULL`, `ended_at TIMESTAMPTZ NULL`, `last_activity_at TIMESTAMPTZ NULL`, `tenant_id?`
  - Uniques/Indexes: `UNIQUE(assessment_version_id, participant_id, attempt_number)`, `(participant_id)`, `(assessment_version_id)`, `(state)`.
  - Notes: `preview/demo` attempts do not count against reattempt limits and may point to draft `assessment_version` for authoring previews; persistence of responses is optional by policy.

- `attempt_item`
  - Columns: `attempt_id INT FK`, `assessment_version_id INT FK`, `section_code TEXT`, `set_code TEXT NULL`, `question_version_id INT FK`, `variant_key JSONB NULL`, `sequence INT`, `presented_at TIMESTAMPTZ NULL`, `first_interaction_at TIMESTAMPTZ NULL`, `answered_at TIMESTAMPTZ NULL`, `effective_marks NUMERIC NULL`
  - Indexes: `(attempt_id)`, `UNIQUE(attempt_id, sequence)`, `(question_version_id)`.

- `attempt_response`
  - Versioned response history (optional to keep only final).
  - Columns: `attempt_item_id INT FK`, `response_version INT`, `response_payload JSONB`, `response_timestamp TIMESTAMPTZ`, `is_final BOOL DEFAULT false`
  - Uniques/Indexes: `UNIQUE(attempt_item_id, response_version)`, `(attempt_item_id, is_final) WHERE is_final = true`.

- `attempt_event`
  - Event stream for audit and reconstructability.
  - Columns: `attempt_id INT FK`, `event_type TEXT`, `event_timestamp TIMESTAMPTZ`, `context JSONB`
  - Indexes: `(attempt_id, event_timestamp)`, `(event_type)`.
  - Partitioning: consider time-based partitioning at scale.

---

### Scoring and Grading
Purpose: Persist auto/manual scoring outputs, per-item and aggregated results, with re-scoring support.

Tables:
- `attempt_result_item`
  - Columns: `attempt_item_id INT FK`, `raw_score NUMERIC NULL`, `effective_marks NUMERIC NULL`, `penalty_applied NUMERIC NULL`, `trait_contributions JSONB NULL`, `grading_method TEXT CHECK (grading_method IN ('auto','manual','ai_assisted'))`, `graded_by TEXT NULL`, `graded_at TIMESTAMPTZ NULL`, `remarks TEXT NULL`
  - Indexes: `(attempt_item_id)`.

- `attempt_result`
  - Columns: `attempt_id INT FK`, `per_section JSONB`, `total_score NUMERIC NULL`, `pass_fail TEXT NULL CHECK (pass_fail IN ('pass','fail'))`, `state TEXT CHECK (state IN ('pending','auto_scored','needs_review','reviewed','finalized','released'))`, `result_release_policy_snapshot TEXT`, `result_revisions JSONB`
  - Indexes: `(attempt_id)`, `(state)`.

---

### Tagging across entities
Purpose: Fast filtering and search by tags; optimize for common paths.

Tables:
- Reuse `tag` as canonical tag table.
- Join tables:
  - `question_tag(question_version_id, tag_id)` (defined above)
  - `assessment_tag(assessment_version_id, tag_id)` — Unique pair; indexes on both columns.
  - `question_bank_tag(question_bank_version_id, tag_id)` — Unique pair; indexes on both columns.

Materialized view (denormalized):
- `mv_tag_index(entity_kind TEXT, entity_uuid UUID, tag TEXT)`
  - Rows for entity kinds: `question`, `assessment`, `question_bank`.
  - Indexes: `(entity_kind, tag)`, `(tag)`.

---

### Views and Materialized Views (by name)
- `mv_question_search` — question search and filters (topics/tags/difficulty/text).
- `mv_assessment_catalog` — listable summary with counts/distributions.
- `mv_attempt_summary` — per-attempt state and progress.
- `mv_results_by_assessment` — aggregate distributions and pass rates.
- `mv_tag_index` — cross-entity tag filtering.

See `@architecture/database-design.md` for indexing/refresh strategies.

---

### Indexing highlights (per table)
- `question_version`: `state`, `difficulty`, GIN on `tsvector`, `(tenant_scope)`.
- `question_topic`: `(topic_id)`, `(question_version_id)`, unique pair.
- `question_bank_membership`: unique pair; `(bank_version_id)`.
- `assessment_version`: `state`, `delivery_model`.
- `assessment_static_item`: `(assessment_version_id, section_code, set_code, order_index)` (unique or leading index, per query).
- `attempt`: unique `(assessment_version_id, participant_id, attempt_number)`; `(participant_id)`, `(state)`.
- `attempt_item`: `(attempt_id)`, unique `(attempt_id, sequence)`.
- `attempt_event`: `(attempt_id, event_timestamp)`; consider partitioning.
- `attempt_result`: `(attempt_id)`, `(state)`.

---

### Notes on soft deletes and version immutability
- Headers (`question`, `question_bank`, `assessment`) and their versions carry `deleted_at`. Avoid updating rows in version tables beyond audit-affecting fields; use `state` for lifecycle and `deleted_at` only for rare administrative cleanup. Active uniqueness should ignore deleted rows via partial unique indexes.

---

### What we’re not modeling (yet)
- Rubric schemas as first-class tables (kept in JSONB under `policy` or version content).
- Exposure control/cooldowns; psychometric readiness metrics; coding judge artifacts.
- Full-blown tenant-specific dynamic attributes (EAV) — intentionally deferred (see architecture doc for stance).


