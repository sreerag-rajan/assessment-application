# Concept: Assessment Questions

Assessment Questions define how specific questions participate in a particular assessment (or its sections/sets). This mapping holds per-assessment configuration such as requiredness, marks, ordering, and time limits. For dynamic sections, concrete items are selected at runtime; static mappings apply to explicitly chosen items.

---

## Goals and non-goals

Goals
- Map published question versions into an assessment’s sets/sections with per-question configuration.
- Support requiredness, marks, and presentation controls at assessment scope (not stored on the question).
- Provide a clear structure for static mappings and for recording dynamic selections per attempt.

Non-goals
- Question authoring and correctness keys (owned by Questions).
- Bank curation and selection logic (configured at Assessment, executed by delivery).
- Global shuffling policies (configured at Assessment/Section; not per-question by default in MVP).

---

## Responsibilities

- For static content: define the exact questions (question_version_id) to deliver, their placement, and per-question overrides.
- For dynamic content: define defaults and capture the selected items per attempt (attempt_item records).
- Respect assessment-level policies (navigation, shuffling, reveal, variant preferences) with optional local overrides only when allowed.

---

## Core model (conceptual)

Static mapping entry
- identity: assessment_version_id, section_id, optional set_id, assessment_question_id
- tenancy: mapping inherits tenant_id implicitly via assessment_version_id (no separate tenant field)
- question_version_id: the immutable question version to deliver
- placement: order_index (within section/set)
- required: boolean
- marks: number (can override section default)
- time_limit_seconds?: number (optional per-question timer)
- visibility_rules?: { show_if?: conditions, hide_if?: conditions } (future extension)
- explanation_reveal_override?: inherit | never | on_submit | after_completion

Dynamic selection (runtime)
- Selected items are not part of the static mapping; they are recorded per attempt:
  - attempt_item_id, attempt_id, assessment_version_id, section_id, set_id?
  - question_version_id (resolved), variant_key (resolved), placement (sequence encountered)
  - effective_marks (computed from section defaults/assessment rules)
  - timestamps (presented_at, answered_at), response payload, scoring info

Sets
- For static content, mappings can be scoped to a specific set_id.
- For dynamic content, selection applies regardless of set unless configured otherwise.

---

## Requiredness, marks, and timing

- required: Set per assessment-question mapping (static) or derived by section defaults (dynamic). This is not stored on the question model.
- marks: May be set on each mapping, or defaulted by section (e.g., 2 marks each). Dynamic selections use section defaults unless overridden by policy.
- negative_marking: Governed by assessment policy; per-question overrides allowed only if permitted by assessment config.
- time limits: An assessment or section can set a global or per-section timer; a mapping can optionally specify a stricter per-question limit.

---

## Ordering and presentation

- order_index defines placement for static items; effective order may be affected by assessment/section shuffling.
- numbering_mode (continuous vs per_section) is assessed at the assessment level; mapping does not change numbering semantics.
- explanation reveal follows assessment policy, unless an allowed override is explicitly set.

---

## Interactions

- Assessment: Owns sections/sets and global policies (navigation, shuffling, reveal, variant preferences).
- Questions: Supplies immutable question versions; explanations are shown per assessment policy.
- Attempts: Persist the resolved items (especially for dynamic sections), including chosen variants and effective marks.
- Tenancy: Referenced questions must be visible to the assessment’s tenant scope (global ∪ same-tenant). Mappings are part of the assessment_version and inherit its tenant_id.

---

## Lifecycle and versioning

- Mappings are part of the published assessment_version snapshot. Any change to static mappings requires a new assessment version.
- Dynamic selections are not baked into the assessment version; they are captured per attempt for auditability.

---

## Example payloads (illustrative)

Static mapping entries
```json
[
  {
    "section_id": "core",
    "set_id": "A",
    "question_version_id": "qv_01ABC",
    "order_index": 1,
    "required": true,
    "marks": 2
  },
  {
    "section_id": "core",
    "set_id": "A",
    "question_version_id": "qv_01ABD",
    "order_index": 2,
    "required": false,
    "marks": 2,
    "time_limit_seconds": 60
  }
]
```

Dynamic attempt items (recorded at runtime)
```json
[
  {
    "attempt_item_id": "ai_01X",
    "attempt_id": "att_01",
    "assessment_version_id": "av_01",
    "section_id": "adaptive",
    "question_version_id": "qv_09ZZ",
    "variant_key": { "language": "hi-IN", "script": "Deva" },
    "sequence": 1,
    "effective_marks": 1
  }
]
```


