# Concept: Assessment Attempts

An Assessment Attempt ties a participant to a specific published assessment version and tracks the entire delivery lifecycle: start/pause/resume/submit, items delivered (with versions and variants), responses (typed by question type), and event logs for auditability. Dynamic selection is realized at this layer: the exact questions asked are snapshotted per attempt.

---

## Goals and non-goals

Goals
- Record who attempted what (participant) and which assessment version, including attempt number and reattempt eligibility.
- Persist item delivery snapshots with question_version_id and resolved variant_key.
- Capture responses with timestamps and handle per-type response payloads.
- Maintain a robust event log (optionally including response change history) for auditability and appeals.
- Support deterministic reconstruction of an attempt for scoring, review, and re-scoring.

Non-goals
- Authoring (Questions/Question Banks) or assessment configuration (Assessment).
- Scoring/Grading logic (covered by Scoring & Grading; attempts only store raw inputs and states).
- RBAC, identity verification, or proctoring (out of v0 scope).

---

## Identity and linkage

- attempt_id (stable)
- assessment_version_id (the immutable blueprint used)
- tenant_id?: string (present when multi-tenant is enabled; omitted in single-tenant mode)
- participant_id (user/test-taker identity)
- attempt_number (1, 2, …) computed per participant per assessment
- set_id? (if sets are used)
- variant_preferences_snapshot: the effective preferences at start (for audit)

Reattempt policy
- Attempts are allowed based on assessment attempts_allowed (in Assessment).
- If attempts_allowed is null/undefined: treated as 1 in MVP.
- System enforces max attempts; further starts are blocked or require admin override.

---

## Attempt states and timing

- States: created → in_progress → paused → in_progress → submitted → (graded|finalized) or abandoned/expired/invalidated
- created_at, started_at, submitted_at, ended_at?, last_activity_at
- pause/resume counters (optional)
- abandonment: no activity beyond a policy-defined window; marked abandoned with timestamp

---

## Items and responses

Item snapshot (per attempt_item)
- attempt_item_id
- attempt_id, assessment_version_id, section_id, set_id?
- question_version_id
- variant_key (resolved at time of presentation)
- sequence (1-based order of presentation within section)
- presented_at, first_interaction_at?, answered_at?
- effective_marks (from assessment/section defaults or mapping)

Response record (per attempt_item)
- response_payload: typed by question.type; examples:
  - single_select: { option_id, other_text? }
  - multi_select: { option_ids: [] }
  - fill_blanks: { values: [{ blank_id, text }] }
  - free_text: { text }
  - file_uploads: { files: [{ file_id, name, mime_type, size }] }
  - range: { value }
  - coding: { language, code, assets? }
- response_version: monotonically increasing integer per item (starts at 1)
- response_timestamp: when this version was saved
- is_final: boolean (true when attempt is submitted or item is locked)

Notes
- For high-stakes, response change history is commonly retained (see Event log).
- For low-stakes/surveys, retaining only the final response can be acceptable; make this policy-configurable at assessment level.

---

## Event log and response change history

Enterprise practice
- High-stakes systems typically keep a full event stream per attempt: item_presented, answer_changed, item_navigation, section_transition, autosave, submit, pause, resume, timeout, etc.
- Answer change history is recommended for audit/appeals: each change creates an event referencing attempt_item_id with old→new diff metadata.

Event record (attempt_event)
- attempt_event_id
- attempt_id
- tenant_id?
- event_type: one of [
  item_presented, answer_saved, answer_changed, item_cleared,
  item_navigation, section_entered, section_left,
  pause, resume, autosave, submit_requested, submitted,
  timeout, abandoned, invalidated
]
- event_timestamp
- context: { attempt_item_id?, question_version_id?, variant_key?, old_response?, new_response?, device?, ip?, user_agent? }

Policy
- response_history_policy: none | final_only | full_history
  - none: only events without response diffs
  - final_only: keep last response per item; events still tracked
  - full_history: keep every change with diffs
- In MVP, recommend final_only for surveys; full_history for graded/behavioral where appeals may occur.

---

## Dynamic selection realization

- If Assessment section is dynamic, selection occurs:
  - at attempt start (batch selection) or
  - progressively as the user advances (progressive/adaptive)
- Selected question_version_ids and the chosen variant_key are written to attempt_items upon presentation, guaranteeing reconstructability.
- Tenant scope: selection pools include (global ∪ same-tenant) content when multi-tenant is enabled; in single-tenant mode, all content is effectively global.
- Constraints and progression decisions should be logged via decision events for audit (optional in MVP).

---

## Integrity and consistency

- Every attempt_item MUST reference a published question_version_id and the assessment_version_id that led to selection.
- variant_key is locked for the item when presented and reused for subsequent renders.
- Idempotent saves: repeat saves with same response_version are ignored; next version must increment.
- Concurrency: if two saves race, reject the stale one (optimistic version check) or auto-merge for compatible types (e.g., partial fill blanks).

---

## Example records (illustrative)

Attempt (created)
```json
{
  "attempt_id": "att_01",
  "assessment_version_id": "av_123",
  "participant_id": "user_42",
  "attempt_number": 1,
  "state": "created",
  "created_at": "2025-11-10T10:00:00Z"
}
```

Attempt item (presented)
```json
{
  "attempt_item_id": "ai_1001",
  "attempt_id": "att_01",
  "assessment_version_id": "av_123",
  "section_id": "core",
  "question_version_id": "qv_789",
  "variant_key": { "language": "hi-IN", "script": "Deva" },
  "sequence": 1,
  "presented_at": "2025-11-10T10:02:00Z",
  "effective_marks": 2
}
```

Response versioning (change history)
```json
{
  "attempt_item_id": "ai_1001",
  "response_version": 2,
  "response_payload": { "option_id": "B" },
  "response_timestamp": "2025-11-10T10:03:15Z",
  "is_final": false
}
```

Event (answer_changed)
```json
{
  "attempt_event_id": "evt_777",
  "attempt_id": "att_01",
  "event_type": "answer_changed",
  "event_timestamp": "2025-11-10T10:03:15Z",
  "context": {
    "attempt_item_id": "ai_1001",
    "question_version_id": "qv_789",
    "old_response": { "option_id": "A" },
    "new_response": { "option_id": "B" }
  }
}
```


