# Concept: Questions

Questions are the atomic building block of the assessment domain. A question is a prompt (text, media, or both) that expects a response, optionally with correctness semantics. This document defines the concept, responsibilities, types, configurations, behaviors, and lifecycle for Questions. Marks/weights are explicitly out of scope here and are defined only when a question is associated with an assessment.

---

## Goals and non-goals

Goals
- Enable creation, editing, review, publishing, and archival of questions.
- Support multiple question types and rich content (text, images, HTML, code snippets, attachments).
- Provide first-class tagging (topics) and difficulty (including per-topic difficulty for multi-topic items).
- Support variants (India-first): language/script/locale, accessibility-friendly, and bandwidth-friendly versions while preserving response structure and stable option ids.
- Support multi-tenancy: questions can be global (shared) or tenant-owned; reads include (global ∪ tenant), writes default to tenant scope.
- Define validations and constraints per type; ensure consistent authoring and runtime behavior.
- Support behavioral (non-correctness) questions with scoring keys that map to traits/dimensions.
- Make questions versioned and auditable; delivery references specific versions.

Non-goals (here)
- Assigning marks/weights (handled by Assessment Question Management).
- Proctoring or anti-cheating policies.
- Full RBAC; personas exist but no permissions are enforced in v0.

---

## Responsibilities of the Questions module

- Authoring: Create/update question content, type, options, validations, tags, difficulty, and metadata.
- Curation: Search and organize by tags/topics, difficulty, and other metadata; move questions in/out of banks.
- Versioning: Draft → review → published → archived; immutability of published versions.
- Validation: Enforce type-specific rules at authoring time and at runtime.
- Auditability: Maintain provenance (author/source), change history, and references to related banks/assessments.

---

## Core model (conceptual)

- Identity
  - id (stable), version_id (immutable for a published snapshot)
  - created_at, updated_at, created_by, updated_by
- Tenancy
  - tenant_scope: "global" | "tenant"
  - tenant_id?: string (present when tenant_scope="tenant"; NULL/absent for global)
- Content
  - stem: prompt body; supports plaintext and HTML (sanitized); may embed images and inline code samples
  - media_attachments: zero or more attachments (images, audio, diagrams, etc.)
  - auxiliary_materials: references to passages, exhibits, or linked resources
- Variants (high level)
  - A question version may have one or more variants that adapt content for language/locale/script, accessibility, and media profile.
  - Variants inherit structure; they override only presentation content (stem, option labels, media) and must preserve response shape and option ids.
- Classification
  - topics: array of topic ids (from a canonical taxonomy)
  - difficulty: overall difficulty (e.g., integer scale or enumerated band like easy/medium/hard)
  - per_topic_difficulty (optional): map of topic_id → difficulty override
- Type and constraints
  - type: one of the supported types (see below)
  - type_config: type-specific configuration object (validations, option structures, limits, etc.)
- Correctness and scoring semantics
  - correct_answer: present for objective items (where applicable)
  - behavioral_scoring_key: present for behavioral items; maps responses to trait/dimension scores; no single “correct” answer
- Explanations and feedback (optional; mostly for objective items)
  - general_explanation?: rich text shown after answering (e.g., solution rationale)
  - per_option_feedback?: map option_id → string (for select types)
  - per_blank_feedback?: map blank_id → string (for fill-in-the-blanks)
  - reveal_policy_hint?: never | on_submit | after_completion | assessment_controlled (timing ultimately governed by assessment settings)
- Metadata
  - source, license, tags (freeform, separate from topics), difficulty_rationale (optional), editorial_notes
- State and versioning
  - state: draft | ready_for_review | published | archived
  - versioning model: publishing freezes content; subsequent edits create a new version; versions preserve tenant scope

---

## Supported question types and configurations

Below is a catalogue of supported types with their required and optional configurations. Additions are possible without breaking existing types.

1) Single Select
- Description: Choose exactly one option.
- Config
  - options: array of { id, label (text/HTML), media? }
  - correct_option_id? (optional if not graded)
  - Option shuffling is controlled at the assessment level (not here)
  - allow_other?: boolean (captures free text when “Other” is selected)
  - explanations?: { general_explanation?: string (HTML ok), per_option_feedback?: { [option_id]: string } }
  - reveal_policy_hint?: never | on_submit | after_completion | assessment_controlled
  - validation: note—requiredness is configured at the assessment level (not here)
- Response shape: { option_id, other_text? }

2) Multi Select
- Description: Choose one or more options.
- Config
  - options: array of { id, label (text/HTML), media? }
  - correct_option_ids?: array (optional if not graded)
  - min_selections?: number, max_selections?: number
  - Option shuffling is controlled at the assessment level (not here)
  - partial_credit_policy?: none | per_option | custom_key (applies only in scoring docs; not executed here)
  - explanations?: { general_explanation?: string, per_option_feedback?: { [option_id]: string } }
  - reveal_policy_hint?: never | on_submit | after_completion | assessment_controlled
  - validation: note—requiredness is configured at the assessment level (not here)
- Response shape: { option_ids: [] }

3) Fill in the Blanks
- Description: Provide text values for one or multiple blanks.
- Config
  - blanks: array of { id, placeholder?, max_chars?, pattern? (regex), case_sensitive?: boolean }
  - correct_answers?: array per blank (optional; supports multiple acceptable answers per blank)
  - explanations?: { general_explanation?: string, per_blank_feedback?: { [blank_id]: string } }
  - reveal_policy_hint?: never | on_submit | after_completion | assessment_controlled
  - validation: note—requiredness per blank is configured at the assessment level (not here)
- Response shape: { values: [{ blank_id, text }] }

4) Free Text
- Description: Long-form textual answer.
- Config
  - max_chars?: number, min_chars?: number
  - expected_points_of_evidence?: array of strings (grading guide only; not auto-scored here)
  - rich_text_allowed?: boolean (if true, sanitized HTML allowed)
  - validation: note—requiredness is configured at the assessment level (not here)
- Response shape: { text }

5) File Uploads
- Description: One or more files as the answer.
- Config
  - max_files?: number (default 1)
  - allowed_mime_types?: array (e.g., application/pdf, image/png)
  - max_file_size_mb?: number (per file)
  - total_max_size_mb?: number (optional)
  - require_preview_image?: boolean (for faster review UX; generated server-side)
  - validation: note—requiredness is configured at the assessment level (not here)
- Response shape: { files: [{ file_id, name, mime_type, size }] }

6) Range (Likert / Scale)
- Description: Numeric scale (e.g., 1–5) or labeled scale.
- Config
  - min: number, max: number
  - step?: number (default 1)
  - left_label?: string, right_label?: string
  - anchors?: array of { value, label } (optional, for labeled points)
  - correct_value? (optional; typically omitted for surveys/behavioral)
  - validation: note—requiredness is configured at the assessment level (not here)
- Response shape: { value: number }

7) Coding
- Description: Submit code that is evaluated against test cases.
- Config
  - languages: array of allowed languages (e.g., rust, python, javascript)
  - starter_code?: map language → string
  - time_limit_ms?: number, memory_limit_mb?: number
  - test_cases: array of { id, input, expected_output, visibility: public|hidden }
  - sandbox_requirements?: e.g., container image, resource caps
  - correctness_policy?: all_tests | partial_allowed
  - validation: note—requiredness is configured at the assessment level (not here)
- Response shape: { language, code, assets? }

Additional common types (optional extensions)
- True/False (mode of Single Select with 2 options)
- Numeric (bounded numeric input with min/max/step)
- Date/Time (calendar/time input with min/max, format rules)
- Matrix/Grid (compound selection across rows/columns)

---

## Variants

Enterprise-grade variant handling ensures localized/adapted content without changing item semantics.

- Data model
  - question_version_id (immutable) → many question_variant records
  - variant_key: structured key (e.g., language: hi-IN, script: Deva, modality: text, accessibility: sr-friendly, bandwidth: low)
  - Overrides: stem, option labels, media assets, accessibility notes; response structure and option ids remain identical
- Identifiers and equivalence
  - Stable option ids across all variants; only labels/media change
  - Automated checks ensure option counts and ids match the base version
- Selection and delivery
  - Variant resolution occurs after item selection and before rendering
  - Resolution order: user preference → assessment default → organization default → base
  - The chosen variant_key is locked at attempt start and stored with events for auditability
- Authoring and QA
  - Translation memory and glossaries for consistency
  - Render checks (RTL/LTR, line breaks, math typesetting), accessibility passes
- Versioning policy
  - Variants are part of a published question version; publishing freezes included variants
  - Substantive changes to any variant (that alter meaning/difficulty) require a new question version
  - Non-substantive fixes can be tracked as errata but still snapshotted

---

## Tagging, topics, and difficulty

- Topics
  - Questions can reference one or more topics from a canonical taxonomy.
  - Topic choices should be curated (not freeform) for consistent querying and reporting.
- Difficulty
  - Each question has an overall difficulty (e.g., scale 1–5 or banded enums).
  - For multi-topic questions, per_topic_difficulty may override overall difficulty for some topics.
- Authoring guidance
  - Encourage rationale or notes for chosen difficulty.
  - Enable search and bank curation by topic/difficulty.
- Selection hooks (used by dynamic/adaptive flows)
  - Filtering: by topic(s) and difficulty band(s).
  - Progression: increase/decrease difficulty depending on prior responses.
  - Distribution: meet target topic/difficulty quotas over an assessment.

---

## Behavioral questions (non-correctness)

Some assessments (e.g., behavioral/psychometric) do not define “correct” answers. Instead, each response maps to contributions on one or more traits/dimensions.

- behavioral_scoring_key
  - For selection-based types: per option_id → map of { trait_id → score_delta }
  - For range types: value → map of { trait_id → score_delta } (or piecewise ranges)
  - For free text: optional rubric hints; automated scoring is out of scope initially
- Traits/dimensions
  - Defined separately (e.g., conscientiousness, extroversion), not tied to a single question
  - Assessment-level reporting aggregates per-trait totals
- Notes
  - Behavioral scoring keys are versioned with the question
  - No single correct_answer; scoring is descriptive, not normative

---

## Validation and constraints (cross-cutting)

- Requiredness: configured at the assessment question level, not on the question
- Limits: max/min characters, numeric ranges and steps, max/min selections
- File rules: allowed types, sizes, and counts
- Option rules: unique option ids and non-empty labels
- HTML content: sanitized and validated for allowed tags/attributes
- Accessibility: alt text for meaningful images; transcripts/captions where appropriate
- Internationalization: content may have language variants; stem and options can be localized
- Performance: index common filters (topics, difficulty); avoid fetching heavy attachments unless requested

---

## Explanations and reveal policy

- Purpose: Provide immediate learning feedback for objective items (e.g., why the correct answer is correct, common misconceptions).
- Applicability: Primarily for Single Select, Multi Select, and Fill in the Blanks. Optional for others.
- Content forms:
  - general_explanation: a single rationale shown regardless of which option was selected
  - per_option_feedback: tailored feedback for each option (e.g., “A is close but misses X”)
  - per_blank_feedback: tailored feedback per blank in multi-blank items
- Reveal timing:
  - Controlled by assessment delivery policy; the question stores hints via reveal_policy_hint, but runtime decides when to show (never, on submit, or after completion).
- Versioning: Explanations are part of the question version; substantive changes warrant a new version for auditability.

---

## Lifecycle and versioning

- States: draft → ready_for_review → published → archived
- Publishing produces an immutable version snapshot (version_id). Any subsequent edit creates a new draft version.
- Deprecation: published questions can be archived; existing deliveries keep referring to the original version for auditability.
- Compatibility: avoid breaking changes across versions used in active/past assessments (e.g., removing options that were delivered).

---

## Media and content rules

- Stem and options support plaintext and sanitized HTML (rich text). Disallow dangerous tags and scripts.
- Attachments: images (PNG/JPEG/SVG), audio, diagrams; store references (URIs) and metadata (mime, size, hash).
- Code snippets in non-coding questions are display-only; syntax highlighting is a presentation concern.
- Large assets: prefer preprocessed thumbnails/previews for authoring UX and review flows.

---

## Example payloads (illustrative)

Single Select (objective)
```json
{
  "type": "single_select",
  "topics": ["algebra.linear_equations"],
  "difficulty": 2,
  "stem": { "format": "html", "value": "<p>Solve for x: 2x + 3 = 11</p>" },
  "options": [
    { "id": "A", "label": "x = 3" },
    { "id": "B", "label": "x = 4" },
    { "id": "C", "label": "x = 5" }
  ],
  "correct_option_id": "B",
  "explanations": {
    "general_explanation": "<p>Subtract 3 to get 2x = 8, then divide by 2 to get x = 4.</p>",
    "per_option_feedback": {
      "A": "If 2x + 3 = 11 and x = 3, then 2*3 + 3 = 9, not 11.",
      "B": "Correct: 2*4 + 3 = 11.",
      "C": "If x = 5, 2*5 + 3 = 13, not 11."
    }
  },
  "reveal_policy_hint": "on_submit",
  "validation": { "required": true },
  "state": "draft"
}
```

Multi Select (behavioral with scoring key)
```json
{
  "type": "multi_select",
  "topics": ["behavior.teamwork"],
  "difficulty": 1,
  "stem": { "format": "text", "value": "Pick the statements that best describe you:" },
  "options": [
    { "id": "A", "label": "I enjoy coordinating group efforts." },
    { "id": "B", "label": "I prefer working alone." },
    { "id": "C", "label": "I help mediate conflicts." }
  ],
  "behavioral_scoring_key": {
    "A": { "collaboration": 2 },
    "B": { "independence": 2 },
    "C": { "conflict_resolution": 2 }
  },
  "validation": { "required": false, "min_selections": 1, "max_selections": 2 },
  "state": "draft"
}
```

Range (progression-friendly)
```json
{
  "type": "range",
  "topics": ["satisfaction.nps"],
  "difficulty": 1,
  "stem": { "format": "text", "value": "How likely are you to recommend this product?" },
  "range": { "min": 1, "max": 5, "step": 1, "left_label": "Not at all", "right_label": "Very likely" },
  "validation": { "required": true }
}
```

Coding
```json
{
  "type": "coding",
  "topics": ["algorithms.strings"],
  "difficulty": 3,
  "stem": { "format": "html", "value": "<p>Implement function that reverses words in a string.</p>" },
  "languages": ["rust", "python"],
  "starter_code": {
    "rust": "fn reverse_words(s: &str) -> String { /* ... */ }",
    "python": "def reverse_words(s: str) -> str:\n    pass"
  },
  "time_limit_ms": 2000,
  "memory_limit_mb": 256,
  "test_cases": [
    { "id": "t1", "input": "hello world", "expected_output": "world hello", "visibility": "public" },
    { "id": "t2", "input": "a b  c", "expected_output": "c b  a", "visibility": "hidden" }
  ],
  "correctness_policy": "all_tests"
}
```

---

## Interactions with other modules

- Question Bank: Questions are curated into banks for reuse and selection constraints.
- Assessment Management: Assessments reference questions directly or via banks (static/dynamic/adaptive).
- Assessment Question Management: Assigns marks/weights and per-assessment behaviors (e.g., requiredness, option/question shuffling, navigation rules); not stored on the question itself. Variant preference can be set at assessment or organization level; final resolution occurs at delivery time.
- Tenancy: When IS_MULTI_TENANT=true, reads include global+tenant-owned; writes create tenant-owned versions unless publishing global (admin-only). When false, behaves as single-tenant.
- Scoring and Grading: Uses correct_answer or behavioral_scoring_key to compute outcomes; manual grading applies to subjective types.

---

## Quality, accessibility, and compliance (authoring guidance)

- Provide alt text for meaningful images; avoid critical information encoded only in color.
- Keep reading level appropriate; avoid ambiguous wording in objective items.
- Disclose media licenses and sources; avoid copyrighted content without permission.
- Localize content where relevant; ensure measurement units and cultural references are clear.


