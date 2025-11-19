# Concept: Assessment

An Assessment is the core runnable entity that defines how a set of questions is delivered to a participant. It captures configuration such as graded vs survey/behavioral, delivery model (static/dynamic/hybrid), timing, navigation, shuffling, sets, sections/parts, and scoring/grading policies. It references questions directly (static) and/or defines rules to select/generate questions (dynamic).

---

## Goals and non-goals

Goals
- Define end-to-end delivery configuration for an attempt: timing, navigation, reveal policies, variant preferences.
- Support static, dynamic, and hybrid question sourcing (including sets and sections/parts).
- Configure marks, pass marks, and scoring/grading policies for graded assessments; support survey and behavioral types too.
- Publish immutable assessment versions (forms/blueprints) for auditability; attempts always reference the exact version.

Non-goals (here)
- Question authoring (handled by Questions).
- Bank curation (handled by Question Banks).
- Low-level selection/generation algorithms (documented in selection strategies; configured here).
- RBAC and proctoring (out of v0 scope).

---

## Responsibilities

- Orchestrate how questions are sourced (static/dynamic/hybrid) and how they are presented (order, shuffling, navigation).
- Define timing and attempt policies (duration, windows, attempts allowed, resume rules).
- Configure scoring/grading behavior (marks, pass marks, result release policy) or survey/behavioral modes.
- Manage sets (predefined variants of the assessment) and sections/parts (groupings with local rules).
- Enforce variant resolution preferences and explanation reveal policies.
- Provide a publishing workflow to freeze a versioned, immutable assessment form/blueprint.

---

## Core model (conceptual)

- Identity
  - assessment_id (stable), assessment_version_id (immutable snapshot)
  - created_at, updated_at, created_by, updated_by
  - tenant_id?: string (present in multi-tenant mode; omitted/ignored when single-tenant)

- Classification
  - assessment_kind: graded | survey | behavioral
  - delivery_model: static | dynamic | hybrid
  - title, description, instructions

- Timing and availability
  - total_duration_minutes?: number (optional; sections may also carry duration)
  - availability_window?: { starts_at, ends_at }
  - reattempts_allowed?: boolean (default false)
  - attempts_allowed?: number (total attempts per participant, including the first; 1 = no reattempts; >1 enables reattempts; unset is treated as 1 in MVP)
  - resume_policy?: disallow | allow_same_device | allow_any_device

- Navigation and UX
  - navigation_mode: linear | free
  - allow_backtrack?: boolean
  - allow_review_marking?: boolean (flag questions for review)
  - palette_visibility?: none | section | entire_assessment

- Shuffling and presentation
  - shuffle_questions?: boolean (default false; can be overridden per section)
  - shuffle_options?: boolean (default false; applies to select-type questions; can be overridden per section)
  - numbering_mode?: continuous | per_section

- Variant preferences
  - preferred_variant?: { language?: string, script?: string, accessibility?: string, bandwidth?: string }
  - Variant resolution is performed at delivery time, locked at attempt start, and recorded per delivered item.

- Scoring and grading (for graded/behavioral; survey typically off)
  - total_max_marks?: number
  - pass_marks?: number
  - negative_marking?: { enabled: boolean, per_question_override?: boolean, default_penalty?: number }
  - partial_credit_policy?: none | per_type | rubric_based (applies where relevant)
  - result_release_policy?: on_submit | after_completion | manual_release | never
  - behavioral_profile?: boolean (enables trait-based result views using questions’ behavioral scoring keys)

- Explanations
  - explanation_reveal: never | on_submit | after_completion | manual_release
  - Per-question hints remain advisory; this field governs actual reveal at runtime.

- Sets (optional)
  - sets?: array of { set_id, name, description? }
  - set_assignment: random | round_robin | rule_based (e.g., locale-based)
  - Static content can differ per set; dynamic rules typically shared unless overridden.

- Sections/Parts (optional)
  - sections?: array of {
      section_id,
      name,
      description?,
      duration_minutes?,
      question_limit?: number,          // total questions to present in this section
      must_answer_at_least?: number,    // e.g., 3 out of 5
      must_answer_at_most?: number,     // optional upper bound if allowing choices
      default_marks?: number,           // default per-question marks (overridable in mapping)
      shuffle_questions_override?: boolean?,
      shuffle_options_override?: boolean?,
      dynamic?: {
        mode: bank | progressive | random | ai,
        bank_refs?: [{ bank_version_id, max_questions?: number }],
        constraints?: {
          topics?: { include?: string[], exclude?: string[] },
          difficulty?: { min?: number, max?: number, target_distribution?: { [band: string]: number } },
          types?: string[]
        },
        progression?: { strategy?: "increase_on_correct|decrease_on_incorrect|fixed", step?: number },
        uniqueness?: { avoid_repeats_within_attempt?: boolean },
        ai_guidance?: {
          enabled: boolean,
          topics?: string[],
          difficulty_target?: number,
          content_policies?: string[],
          length_bounds?: { min_words?: number, max_words?: number },
          must_include_elements?: string[],
          disallow_elements?: string[]
        }
      }
    }

- Static mappings (see Assessment Questions doc for details)
  - For static or hybrid sections, associate concrete question_version_ids with marks and local overrides.

- State and versioning
  - state: draft | ready_for_review | published | archived
  - Publishing freezes sets, sections, static mappings, and dynamic blueprints/constraints into assessment_version_id.
  - Dynamic selection produces per-attempt snapshots (selected question_version_ids recorded with events).

---

## Delivery models

- Static
  - All questions are explicitly mapped to the assessment (often per set/section).
  - Deterministic except for shuffling and per-variant rendering.

- Dynamic
  - Questions are selected from one or more banks using constraints; selection occurs at attempt start or per progression step.
  - Progressive mode adjusts difficulty/topic mix in response to performance.
  - AI mode (optional, future) generates questions within configured guardrails.

- Hybrid
  - Some sections are static; others are dynamic.
  - Common for exams that want a fixed core plus adaptive practice or variable components.

---

## Interactions with other modules

- Questions: References published question versions; explanations may be shown per assessment reveal policy.
- Question Banks: Optional sources for dynamic sections; referenced by bank_version_id.
- Assessment Questions: Holds static mappings and per-question overrides (requiredness, marks, time limit per question).
- Attempts: Store chosen set, resolved variant keys, selected questions (for dynamic), timestamps, and responses. In multi-tenant mode, attempts inherit tenant_id from assessment context.
- Scoring and Grading: Applies assessment policies to compute scores/grades or behavioral trait profiles.

---

## Lifecycle and versioning

- States: draft → ready_for_review → published → archived
- Publishing generates assessment_version_id, an immutable blueprint (sets, sections, rules, mappings).
- Dynamic selection is snapshotted per attempt (the exact selected question_version_ids are recorded).
- Changes after publish produce a new draft and later a new version upon re-publish.

---

## Example payloads (illustrative)

Static, graded, with sets
```json
{
  "assessment_kind": "graded",
  "delivery_model": "static",
  "title": "Math Basics",
  "reattempts_allowed": false,
  "attempts_allowed": 1,
  "total_max_marks": 100,
  "pass_marks": 40,
  "shuffle_questions": true,
  "shuffle_options": true,
  "sets": [
    { "set_id": "A", "name": "Set A" },
    { "set_id": "B", "name": "Set B" }
  ],
  "set_assignment": "random",
  "sections": [
    {
      "section_id": "sec1",
      "name": "Core",
      "default_marks": 2
    }
  ]
}
```

Dynamic, progressive, survey
```json
{
  "assessment_kind": "survey",
  "delivery_model": "dynamic",
  "title": "Product Feedback",
  "reattempts_allowed": true,
  "attempts_allowed": 3,
  "explanation_reveal": "after_completion",
  "sections": [
    {
      "section_id": "s1",
      "name": "Feedback",
      "question_limit": 10,
      "dynamic": {
        "mode": "progressive",
        "bank_refs": [{ "bank_version_id": "qbv_123", "max_questions": 50 }],
        "constraints": {
          "topics": { "include": ["satisfaction.nps"] },
          "difficulty": { "min": 1, "max": 3 }
        },
        "progression": { "strategy": "increase_on_correct|decrease_on_incorrect", "step": 1 }
      }
    }
  ]
}
```

Hybrid, behavioral
```json
{
  "assessment_kind": "behavioral",
  "delivery_model": "hybrid",
  "title": "Teamwork & Reasoning",
  "reattempts_allowed": true,
  "attempts_allowed": 2,
  "behavioral_profile": true,
  "sections": [
    {
      "section_id": "behavior",
      "name": "Behavioral",
      "must_answer_at_least": 3,
      "question_limit": 5,
      "default_marks": 1
    },
    {
      "section_id": "reasoning",
      "name": "Reasoning (Dynamic)",
      "question_limit": 5,
      "dynamic": {
        "mode": "bank",
        "bank_refs": [{ "bank_version_id": "qbv_RSN1", "max_questions": 100 }],
        "constraints": {
          "difficulty": { "min": 2, "max": 4 },
          "types": ["single_select", "multi_select"]
        }
      }
    }
  ]
}
```


