# Concept: Scoring and Grading

Scoring and Grading interpret attempt data to produce per-item scores, section and total scores, pass/fail determinations, behavioral profiles, and feedback. It supports automatic scoring for objective items, manual/rubric-based grading for subjective items, and optional AI-assisted scoring with human review. Results are version-aware and auditable, and can be re-scored when policies change.

---

## Goals and non-goals

Goals
- Compute per-item, per-section, and total scores from attempt responses.
- Support graded, survey, and behavioral assessment kinds; respect assessment policies.
- Enable manual/rubric-based grading and AI-assisted scoring for subjective items.
- Provide clear result states, remarks/feedback, and controlled result release.
- Support re-scoring while preserving previous results for audit.

Non-goals
- Attempt capture (Assessment Attempts).
- Question authoring or correctness key definition (Questions).
- Selection logic (Assessment).

---

## Responsibilities

- Auto-scoring for objective types using question correctness keys (single/multi select, fill blanks, range if configured).
- Manual and rubric-based grading for subjective types (free text, file upload, coding where needed).
- Behavioral scoring using question behavioral_scoring_key (trait aggregations).
- Aggregate and persist section/total scores, pass/fail, and remarks/feedback.
- Manage result states and release policy based on Assessment configuration.
- Provide re-scoring facilities tied to question/assessment versions and policy versions.

---

## Inputs and linkages

- attempt_id, assessment_version_id
- tenant_id? (results are tenant-scoped when multi-tenant is enabled)
- attempt_items with question_version_id, variant_key, effective_marks
- responses (final response per item; access to event history if needed)
- assessment policies (marks, negative marking, partial credit policy, pass marks, release policy)
- question metadata (correct answers, behavioral keys); referenced by question_version_id

---

## Scoring models

Objective auto-scoring
- Single Select: correct_option_id match → full marks; else penalty if enabled.
- Multi Select: configured partial credit policy (none | per_option | custom mapping).
- Fill in the Blanks: per-blank correctness (case sensitivity, patterns); sum per-blank contributions.
- Range/Likert: usually not “correct”; optional target value → binary/gradient scoring if configured.

Subjective/manual scoring
- Free Text: rubric with criteria and point ranges; comments captured.
- File Uploads: rubric, checklist; external tools may assist.
- Coding: auto-judging by test cases (all or partial); manual override allowed; style/rubric additions optional.

Behavioral scoring
- Each response contributes deltas to traits/dimensions as defined per question version.
- Aggregate trait scores across items/sections; produce profile summaries.

Negative marking and partial credit
- Negative marking may be global with per-question override (if enabled by Assessment).
- Partial credit policy applied per type or via rubric/custom mapping.

---

## Aggregation

- Item score: derived from model above; include effective_marks and penalties.
- Section score: sum of item scores within the section; respect must_answer_at_least/at_most constraints.
- Total score: sum across sections (or weighted if configured in future).
- Pass/fail: compare total score to pass_marks (graded assessments).
- Behavioral profile: aggregate trait vectors; no “pass/fail” but thresholds or interpretations may be configured.

---

## Result states and release

- States: pending → auto_scored → needs_review → reviewed → finalized → released
- Auto-scored items immediately contribute to provisional totals.
- Manual grading queues items into needs_review; reviewer actions move to reviewed.
- Finalized locks the result; released obeys result_release_policy (on_submit, after_completion, manual_release, never).
- Remarks/feedback: optional per-item and overall text; explanations may be shown based on assessment policy.

---

## Re-scoring

- Triggers: policy changes, correction to correctness keys, rubric updates, or appeal outcomes.
- Versioning: re-scoring always references the same question_version_id and assessment_version_id used in the attempt.
- Process:
  1) Create a re-scoring job with scope (attempt(s), section(s), item(s)).
  2) Apply new scoring rules/keys to stored responses.
  3) Produce a new result revision with full audit trail (who/when/why).
  4) Optionally release updated results according to policy.
- History: prior results remain accessible; all revisions are auditable.

---

## Data model (conceptual)

Per item result
- attempt_item_id
- tenant_id?
- raw_score, effective_marks, penalty_applied?
- trait_contributions? (for behavioral)
- remarks? (grader comments)
- graded_by?, graded_at?, grading_method: auto | manual | ai_assisted

Attempt result
- attempt_id, assessment_version_id
- tenant_id?
- per_section: [{ section_id, score }]
- total_score
- pass_fail?: "pass" | "fail"
- behavioral_profile?: { trait_id → score }
- state: pending | auto_scored | needs_review | reviewed | finalized | released
- result_release_policy_snapshot
- result_revisions: [{ revision_id, reason, created_at, created_by }]

---

## Example (illustrative)

Auto-scored objective
```json
{
  "attempt_item_id": "ai_1001",
  "raw_score": 2,
  "effective_marks": 2,
  "grading_method": "auto"
}
```

Manual graded free text
```json
{
  "attempt_item_id": "ai_2002",
  "raw_score": 4,
  "effective_marks": 4,
  "remarks": "Addresses key points; minor clarity issues.",
  "graded_by": "grader_7",
  "graded_at": "2025-11-10T12:00:00Z",
  "grading_method": "manual"
}
```

Attempt result
```json
{
  "attempt_id": "att_01",
  "per_section": [
    { "section_id": "core", "score": 50 },
    { "section_id": "adaptive", "score": 20 }
  ],
  "total_score": 70,
  "pass_fail": "pass",
  "state": "finalized",
  "result_release_policy_snapshot": "after_completion"
}
```


