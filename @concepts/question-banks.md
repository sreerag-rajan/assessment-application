# Concept: Question Banks

Question Banks are simple logical groupings of questions. They act like buckets/folders to curate sets of questions that can later be used by assessments (especially dynamic selection). Banks themselves are not assessments and carry no delivery behavior such as marks, requiredness, shuffling, or navigation rules.

---

## Goals and non-goals

Goals
- Provide a lightweight container to organize questions for reuse.
- Support versioning so a bank’s composition can be snapshotted and audited.
- Support variant preferences (e.g., preferred language/script/locale) for future selection, without duplicating question content.
- Support multi-tenancy: banks can be global or tenant-owned; reads include (global ∪ tenant), writes default to tenant scope.

Non-goals (here)
- No scoring/marks or delivery behavior (handled by assessment-level configuration).
- No complex blueprints/quotas or psychometric governance in MVP.
- No selection logic embedded in the bank (dynamic selection is handled by assessments).

---

## Responsibilities

- Authoring: Create/update bank metadata (name, description, tags).
- Membership: Add/remove questions to/from the bank (by question_version_id).
- Versioning: Publish immutable versions of the bank’s membership and metadata.
- Variant preferences (optional): Store default variant hints (e.g., hi-IN/Deva) to guide future selection.
- Auditability: Record who changed what and when; maintain history of bank versions.

---

## Core model (conceptual)

- Identity
  - bank_id (stable), bank_version_id (immutable snapshot)
  - created_at, updated_at, created_by, updated_by
- Tenancy
  - tenant_scope: "global" | "tenant"
  - tenant_id?: string (present when tenant_scope="tenant"; NULL/absent for global)
- Metadata
  - name, description
  - tags (freeform labels for organization/search; distinct from topic taxonomy)
- Membership
  - question_version_ids: array of referenced questions (published question versions only)
  - membership_notes? (optional rationale for curation decisions)
- Variant preferences (optional)
  - preferred_variant: structured hint (e.g., language: hi-IN, script: Deva); does not change question content
  - note: actual variant resolution occurs at delivery time; banks only express preferences
- State and versioning
  - state: draft | published | archived
  - Publishing freezes membership, metadata, and variant preferences into bank_version_id

---

## Interactions with other modules

- Questions: Banks reference published question versions; adding a draft question is not allowed.
- Assessment Management: Assessments may link to one or more banks (especially for dynamic selection). The assessment governs selection rules and delivery behavior.
- Assessment Question Management: Assigns marks/weights and per-assessment behaviors; not stored on the bank.
- Variants: Banks can express default preferences; the final variant is resolved during delivery and recorded with the attempt.
- Tenancy: When IS_MULTI_TENANT=true, dynamic selection sees (global ∪ tenant-owned) content; writes create tenant-owned banks unless publishing global (admin-only).

---

## Lifecycle and versioning

- States: draft → published → archived
- Publishing creates bank_version_id, an immutable snapshot of membership and metadata.
- Edits after publishing create a new draft that may later be published as a new version.
- Archived banks/versions remain available for audit; active deliveries that referenced a version remain tied to it.

---

## Minimal API shapes (illustrative)

Create bank (draft)
```json
{
  "name": "Algebra Practice Items",
  "description": "General algebra items for practice and dynamic selection.",
  "tags": ["algebra", "practice"],
  "preferred_variant": { "language": "hi-IN", "script": "Deva" }
}
```

Add membership (draft)
```json
{
  "question_version_ids": [
    "qv_01GX...",
    "qv_01GY...",
    "qv_01GZ..."
  ]
}
```

Publish bank
```json
{
  "bank_id": "qb_01AA...",
  "action": "publish"
}
```

Published bank version (snapshot; read-only)
```json
{
  "bank_version_id": "qbv_01PK...",
  "bank_id": "qb_01AA...",
  "name": "Algebra Practice Items",
  "description": "General algebra items for practice and dynamic selection.",
  "tags": ["algebra", "practice"],
  "preferred_variant": { "language": "hi-IN", "script": "Deva" },
  "question_version_ids": ["qv_01GX...", "qv_01GY...", "qv_01GZ..."],
  "state": "published",
  "published_at": "2025-11-10T10:00:00Z"
}
```

---

## Future extensions (out of MVP scope)

- Criteria-based “smart banks” (auto-membership by topic/difficulty filters).
- Blueprints and quotas (topic/difficulty/type distributions).
- Exposure control and cooldowns; uniqueness constraints.
- Health metrics and psychometric readiness flags.
- Hierarchies and cross-bank deduplication.
- Export/import with dependency bundles.


