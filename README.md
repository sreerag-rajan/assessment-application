# Assessment Application (Backend)

Backend service for conducting online assessments — built for breadth (any “collection of questions for a person to answer”) and depth (from simple surveys to adaptive, graded exams). Narrative-first and concept-led; technical details are captured in separate docs.

---

## What is this?

This is a Rust + Postgres backend for creating, organizing, delivering, and grading online assessments. The term “assessment” is intentionally broad: any collection of questions presented to a person counts — from a survey with no marks, to a high-stakes exam with complex scoring, to adaptive assessments that respond to the participant’s answers.

The system emphasizes:
- Flexibility in how questions are authored, grouped, and delivered
- Transparency and auditability of what was asked, when, and why
- Clear separation between conceptual design (assessments and question banks) and runtime behavior (what a participant experiences)
- Topic- and difficulty-aware selection for dynamic/adaptive assessments
- Variant-aware delivery (language/script/locale, accessibility, media profile) with deterministic resolution and audit
- Multi-tenancy toggle (single codebase): optional tenant scoping via middleware and JWT-provided tenant_id

---

## Core definitions

- Assessment: A collection of questions given to a person to answer. “Collection” is the only hard requirement; everything else is configuration.
- Question: A single prompt. It can have types (e.g., single-choice, multiple-choice, text, numeric), options, validations, and optionally a correct answer.
- Topic/Tags: A question can be tagged with one or more topics from a taxonomy to describe its conceptual area(s).
- Difficulty: A question has a difficulty rating. For multi-topic questions, difficulty may be defined overall and/or per-topic to better control selection constraints.
- Question Bank: A logical grouping of questions based on any concept (topic, difficulty, curriculum, objective). It is not an assessment; it’s a reusable pool.
- Assessment Set: A predefined variant (subset/order) of questions within an assessment. Different participants can receive different sets of the same assessment.
- Variant: A localized/adapted rendering of a specific question version (e.g., hi-IN Devanagari vs en-IN, accessibility-friendly text). Variants preserve response structure and stable option IDs.
- Version: A published snapshot of an artifact (assessment, question bank, question). After publication, subsequent changes produce a new version rather than mutating the published one.

---

## Product scope and capabilities

1) Questions
- Create, edit, and manage questions, their types, options, metadata, and (where relevant) correct responses.
- Support for validation rules and rich metadata like difficulty, tags, and learning objectives.
- Topic tagging and difficulty modeling:
  - Questions can be tagged to one or more topics from a canonical taxonomy.
  - Difficulty is recorded per question; optionally, per-topic difficulty can be captured for multi-topic items.
- Variants (India-first): Language/script/locale variants with stable option IDs; accessibility- and bandwidth-friendly text/media variants. Variant is selected deterministically for each attempt and recorded for audit.

2) Question Bank
- Create logical collections of questions for reuse.
- Curate, search, and manage questions across banks without making banks themselves executable assessments.
- Support topic taxonomies and filtering by topic and difficulty; enable bank-level target distributions (e.g., 30% Topic A at medium difficulty).

3) Assessment Management
- Define assessments and their configuration: duration, availability windows, instructions, grading policy, attempts, navigation rules, etc.
- Build assessments in multiple ways:
  - Static: add specific questions directly.
  - Dynamic: link one or more question banks to pick questions at the start or in real time.
  - Adaptive (future): generate or select questions based on prior responses.
  - Progression rules: configure difficulty curves and topic targets so the experience can become progressively harder/easier based on performance.

4) Assessment Question Management
- Configure how questions behave within a specific assessment:
  - Marks/weights, mandatory/optional, skippable, time-per-question, shuffle, visibility rules.
- Manage dynamic selection and (later) generation pipelines; e.g., constraints like difficulty mix, progression curves, per-topic targets, topic coverage, or question freshness.

5) Assessment Experience
- Handle test-taking: starting, resuming, submitting.
- Persist attempts, responses, timestamps (start/end/per-question), and relevant session context.
- Ensure resilience: idempotent submissions, clear state transitions, and auditable event logs.

6) Scoring and Grading
- Score automatically where possible (e.g., objective items).
- Support manual or rubric-based grading for subjective items (future).
- Persist scores, breakdowns, and result states; enable re-scoring when rules change (via versions).

---

## Assessment types and configuration philosophy

- Static assessments: A fixed set/order of questions is attached directly to the assessment. Every participant sees the same content, or one of predefined sets.
- Dynamic assessments: The assessment links to one or more question banks; questions are selected:
  - At start-time, assembling a unique paper per participant
  - Or progressively, selecting the next question as the participant advances
  - With constraints such as topic quotas and difficulty progression curves that respond to performance
- Adaptive assessments (future): The next item is selected or generated based on the participant’s previous responses and/or real-time signals, including increasing/decreasing difficulty overall or per topic. (This may include AI-assisted generation; details in dedicated docs.)
- Sets: An assessment may define multiple sets — curated variants of the same assessment. The system assigns one set to each participant when they start.
- Versioning philosophy:
  - Publishing freezes a version; later edits produce a new version.
  - Versions exist for assessments, question banks, and questions.
  - Delivery always references specific versions to guarantee auditability.
  - Migrations and compatibility rules belong in the versioning guide (see docs).

---

## Personas (no RBAC in v0)

- Creator (author/publisher): Designs questions, curates banks, configures assessments, defines sets, and publishes versions.
- Taker (participant/test-taker): Starts an attempt, answers questions, submits, and views results where allowed.

Note: These are conceptual personas for clarity. There is no role-based access control in the initial scope. RBAC and fine-grained permissions can be added later without changing the core concepts.

---

## Product principles

- Simplicity first: “A collection of questions for a person to answer” is the core. Everything else is configuration layered on top.
- Composable concepts: Questions → Banks → Assessments → Sets/Versions. Each concept stands alone and composes cleanly with others.
- Auditability by design: Every delivered item and outcome should be explainable by versioned, immutable references.
- Determinism where it matters: Given the same inputs and versioned rules, outcomes should be reproducible.
- Extensibility: New question types, selection strategies, scoring rules, and integrations should be addable without breaking what exists.
- Pragmatic scalability: Favor predictable performance and operational clarity over premature optimization.

### Non-goals (initially)
- Proctoring, identity verification, or anti-cheating mechanisms
- Payment processing or e-commerce
- Frontend delivery/UI (this repository is backend-only)
- Complex organizational RBAC policies (deferred)

---

## Architecture at a glance

- Language and runtime: Rust
- Database: Postgres
- Service focus: A stateless web application server with persistent storage, designed to be horizontally scalable.
- Data design: Strongly typed domain, versioned artifacts, and append-friendly logs for attempts/events.
- Interfaces and clients: HTTP/JSON APIs (details deferred to API docs).
- Variant resolution: Server resolves question variants based on user/assessment preferences (e.g., hi-IN), locks the chosen variant at attempt start, and includes variant keys in events for auditability.
- Multi-tenancy: If IS_MULTI_TENANT=true, middleware validates JWT, extracts tenant_id, and all reads/writes are scoped (tenant-owned ∪ global); if false, middleware is a no-op and app behaves as single-tenant.

### Authentication and authorization

- Authentication (identity): Keycloak (OIDC). It issues JWTs; services validate tokens offline (JWKS) and extract `sub` (user id) and `tenant_id` (via mapper).
- Authorization (permissions): A dedicated Permission service (PDP) evaluates whether a user can perform an action on a resource. Services call PDP from a middleware before handlers.
- Token contents are kept minimal (identity + tenant); services do not call Keycloak for per-request authorization.
- See `@architecture/keycloak-integration.md` and `@architecture/permission-service.md`.

### Observability and ops

- Metrics: Prometheus scrapes services and gateway; Alertmanager handles alerts (latency, errors, availability).
- Tracing: OpenTelemetry SDKs export to an OTel Collector → Tempo/Jaeger.
- Logs: JSON to stdout; Promtail → Loki; dashboards in Grafana.
- Messaging: RabbitMQ with Prometheus metrics and DLQs as per `@architecture/events-and-messaging.md`.

---

## Roadmap (subject to change)

MVP
- Question authoring and bank management
- Static assessments (with sets)
- Assessment experience: attempts, responses, timing
- Basic automatic scoring for objective items

Dynamic selection
- Bank-driven selection at start-time and per-question
- Constraints: topic mix, difficulty distribution and progression curves, uniqueness, and rotation

Versioning and governance
- Versioning across questions, banks, and assessments
- Publication workflow and audit trails
- Re-scoring pathways tied to specific versions

Adaptive and AI (future)
- Response-driven selection
- Optional AI-assisted question generation within governed constraints
- Rubrics and manual grading workflows for subjective items

Operational excellence
- Observability, metrics, and audit/event logs
- Export/import and backups
- Optional RBAC and enterprise features

---

## Documentation index

- docs/architecture.md — System overview and runtime architecture
- docs/domain-model.md — Concepts, aggregates, and relationships
- docs/versioning.md — Versioning model, publication, and compatibility
- docs/api-guidelines.md — API conventions, pagination, errors, idempotency
- docs/security-privacy.md — Data handling, PII, encryption, compliance
- docs/data-modeling.md — Storage entities and integrity constraints
- docs/selection-strategies.md — Dynamic/adaptive selection, progression, and constraint modeling
- docs/variants.md — Variant model, resolution, authoring, QA, and audit
- docs/tenancy.md — Multi-tenancy toggle, middleware contract, and data scoping

(These are placeholders; content will be added as the project evolves.)

---

## Project status

Planning/Pre-MVP. The repository is being set up and the conceptual model is being documented. Implementation details will follow in the technical documents and initial code scaffolding.

---

## License

MIT License. See the LICENSE file (to be added) for details.


