# Rust Implementation Guide: Libraries, Frameworks, and Custom Logic

This document translates the conceptual model and architecture into a concrete Rust stack. It specifies which crates (libraries) to use, what they solve out-of-the-box, and where you will write custom logic. It maps directly to:
- `@architecture`: project structure, middlewares, context propagation, events/messaging, database design
- `@concepts`: questions/banks/assessments/attempts/results
- `@tables`: per-table docs and common access patterns
- `docs/tenancy.md`: toggleable multi-tenancy
- `README.md`: constraints and goals

Rust is strongly typed, async-first, and favors explicit composition. The choices below keep things lightweight, modern, and production-oriented.

---

## Runtime, Workspace, and Foundation

- Async runtime: `tokio` (multi-threaded)
  - Solves: async IO for HTTP, DB, messaging, timers.
  - You will: configure runtime and task limits; use `tokio::spawn` for background tasks.
- Workspace: Cargo workspace with multiple crates
  - Matches `@architecture/project-structure.md` (`services/*`, `shared/*`).
  - You will: create one crate per service (`assessment`, `permission`, `user`) and optional shared crates.
- Language edition: Rust 2021 (or latest stable).

Key crates:
- `tokio` — async runtime
- `anyhow` (internal error aggregation) and `thiserror` (typed domain errors)
- `serde`, `serde_json` — JSON and DTOs
- `once_cell`/`lazy_static` (optional) for singletons if needed (prefer injecting via `AppContext`)

---

## HTTP Server and Middleware Stack

Recommended framework: Axum + Tower
- Why: lightweight, modular, middleware-friendly, type-safe, thriving ecosystem.
- Alternative: Actix Web (mature and fast; different middleware model). The layering here assumes Axum but remains conceptually similar for Actix.

Crates:
- `axum` — router, extractors, `IntoResponse`
- `tower`, `tower-http` — middleware layers (CORS, Compression, Trace, Timeout, Rate limit)
- `http`, `http-body`, `bytes` — low-level types (transitively used)

Mapping to your middleware design (`@architecture/middlewares.md`):
- Request trace id:
  - Use `tower_http::trace::TraceLayer` + a custom layer to set/read `x-request-trace`.
  - You will: implement a small Tower layer that:
    - Reads `x-request-trace` or generates a UUID/ULID.
    - Inserts it into request extensions and the tracing span.
    - Forwards it to downstream HTTP clients (see HTTP client section).
- Tenant verification (toggleable):
  - Implement a custom Tower layer that:
    - If `IS_MULTI_TENANT=false`: pass-through (no-op).
    - Else: verify `x-tenant-key` (JWT or HMAC), extract `tenant_id`, inject `TenantContext` into extensions.
  - Libraries: use the JWT section below for verifying tokens.
- JWT validation (user auth):
  - Implement a Tower layer that:
    - Validates `Authorization: Bearer <jwt>`.
    - Attaches `AuthenticatedUser` to extensions; optionally stores raw bearer on `RequestContext` for propagation.
- Permission check:
  - Implement a Tower layer that:
    - Reads a route-specific permission ID or `(resource, action)`.
    - Calls the `permission` client (HTTP) from within the middleware or attach a marker and have the controller call the client early. Prefer middleware for enforcement symmetry.
    - Caches outcomes (optional) using an in-memory cache (e.g., `moka`) with TTL.
- Additional middlewares from `tower-http`:
  - CORS: `CorsLayer`
  - Compression: `CompressionLayer`
  - Request body size limits: `RequestBodyLimitLayer` or enforce in handlers
  - Timeouts: `TimeoutLayer`
  - Rate limiting: `tower-governor` (community crate)

Out-of-the-box vs custom:
- OOTB: routing, JSON extraction/response, common middlewares, request tracing spans.
- Custom: the four middlewares specified in your docs (trace id injector, tenant verify, JWT validate, permission check).

---

## Logging, Tracing, and Telemetry

Crates:
- `tracing`, `tracing-subscriber` — structured logging with spans
- `tracing-error` — error layer integration
- `tower-http::trace::TraceLayer` — HTTP span hooks
- OpenTelemetry (optional but recommended for prod): `tracing-opentelemetry`, `opentelemetry`, `opentelemetry-otlp`
- Metrics: `metrics`, `metrics-exporter-prometheus` or OpenTelemetry metrics

Approach:
- Initialize `tracing_subscriber` with JSON logs in prod; include fields: `trace_id`, `tenant_id`, `user_id`.
- Add `TraceLayer::new_for_http()` and enrich spans with request/response metadata (status, latency).
- If using OTLP: install a `tracing` layer to export to collector; propagate `trace_id` via headers.
- Log policy: never log raw tokens; log stable ids only (as per `@architecture/middlewares.md`).

Custom logic:
- A small extractor/helper to always attach `trace_id` into spans and `RequestContext`.
- Map domain errors to structured problem details (see Errors section).

---

## Configuration and Environments

Crates:
- `config` — layered config (env, file)
- `dotenvy` — local `.env` support
- `serde` — config deserialization

Approach:
- Load config once on startup; store in `AppContext`.
- Keys from docs: `IS_MULTI_TENANT`, `AUTH_JWKS_URL`, `AUTH_ISSUER`, `AUTH_AUDIENCE`, DB URIs, service base URLs, etc.

Custom logic:
- Strongly typed `AppConfig` struct; validation at startup (fail-fast).

---

## Database Access (Postgres)

Primary recommendation: `sqlx` (async, lightweight, compile-time checked queries)
- Crates/features: `sqlx = { features = ["runtime-tokio-rustls", "postgres", "uuid", "time", "json"] }`
- Pool: built-in `sqlx::Pool<Postgres>`
- Migrations: `sqlx::migrate!()` (embedded) and `sqlx-cli` for creating/running migrations
- Types: `uuid::Uuid`, `time::OffsetDateTime` or `chrono::DateTime<Utc>`, `serde_json::Value`
- Offline compile-time checking: `cargo sqlx prepare` (requires `DATABASE_URL`)

Alternatives:
- `sea-orm` (active-record; good ergonomics, less explicit SQL)
- `diesel` + `diesel_async` (powerful ORM; more macros; async via separate crate)

Mapping to your DB design (`@architecture/database-design.md`, `@concepts/schema-overview.md`, `@tables/*`):
- Cross-cutting columns (`id`, `uuid`, `meta`, timestamps, `deleted_at`, optional `tenant_id`) map to fields in entity structs.
- Soft-delete: enforce via queries and partial unique indexes; do not physically delete by default.
- Tenancy: add `tenant_id` filters in every repository query when enabled:
  - Read: `WHERE (tenant_id = $1 OR tenant_id IS NULL)` for global+tenant-owned
  - Write: set `tenant_id = $1` (from `RequestContext`)
- Versioning: model `*_version` as immutable; updates change state or create new version rows.
- MVs/Views: keep migrations alongside code; refresh via background jobs if needed.

Repository pattern (per `@architecture/project-structure.md`):
- One trait per table/aggregate; concrete `sqlx` implementation bound in DI at startup.
- Typical methods: `create`, `update`, `destroy` (soft), `delete` (hard), `find_one`, `find_all_paginated`.

Custom logic:
- Write SQL (prefer explicit SQL over heavy ORMs).
- Encapsulate pagination/sorting/search patterns per table.
- Enforce state transitions and invariants in the Service layer, not the repository.

---

## Validation and DTOs

Crates:
- `serde` — request/response DTOs
- `validator` — struct-level validation with annotations and `validate()` calls
- Optional OpenAPI: `utoipa` (+ `utoipa-axum`) for API docs generation

OOTB vs custom:
- OOTB: derive `Deserialize/Serialize`; annotate fields with `#[validate(...)]`.
- Custom: map validation errors into a consistent HTTP error shape with `trace_id`.

---

## Error Handling and Standard Response

Crates:
- Internal: `thiserror` for typed errors, `anyhow` for glue layers
- HTTP mapping: implement `IntoResponse` for your error type using the standard envelopes

Approach:
- Define a service-wide `AppError` enum with variants: `BadRequest`, `Unauthorized`, `Forbidden`, `NotFound`, `Conflict`, `Unprocessable`, `TooManyRequests`, `Internal`, etc.
- Success (2xx): always return `{ data, metadata?, message }`.
- Errors (4xx/5xx): always return `{ message, errorcode, error? }`.
- Include `trace_id` (and `request_id`) in logs/traces; do not include them in public error payload unless explicitly needed.
- Avoid catch-all `Result<T, anyhow::Error>` at the edges; map to `AppError` before returning.

Custom logic:
- A thin mapper converting domain/service errors to HTTP status + the standardized error envelope.

---

## Authentication (JWT) and Tenancy

Two approaches, selectable via config:
1) OpenID Connect + JWKS (recommended for production/SSO)
   - Crates: `openidconnect`, `reqwest`, `serde`
   - Solves: fetching and caching JWKS, validating signature (RS256/ES256), claim checks (issuer/audience/exp/nbf)
   - You will: implement a validator component used by the `validate_jwt` middleware; extract `user_id`, `roles`, and keep raw bearer for propagation when needed.
2) Shared secret (HMAC) or static keys (simpler)
   - Crates: `jsonwebtoken`
   - Solves: local HS256/RS256 verification
   - You will: configure secrets/keys and verify tokens; rotate keys operationally.

Tenancy (per `docs/tenancy.md`):
- `verify_tenant` middleware:
  - If `IS_MULTI_TENANT=false`: no-op.
  - If true: validate a tenant token (preferred: JWKS); extract `tenant_id`; attach `TenantContext`.
- Repositories:
  - Enforce tenant scoping in queries.
- Optional defense-in-depth: Postgres RLS policies keyed by `tenant_id`.

---

## IDs: UUID/ULID

Crates:
- `uuid` — generate/parse UUIDs (v4 random, v7 time-ordered recommended)
- `ulid` (optional) — lexicographically sortable IDs

Approach:
- In Postgres: default `gen_random_uuid()` for `uuid` columns.
- In app: generate UUIDv7 for request tracing or external references if you want monotonic-ish ordering.

---

## HTTP Client (Axios-equivalent)

Crates:
- `reqwest` — async HTTP client (Tokio); JSON helpers; TLS via rustls
- Retries/backoff: `reqwest-middleware` + `reqwest-retry` or `backoff`

Approach:
- Build clients under `utils/clients/*` per `@architecture/project-structure.md`.
- Always forward:
  - `x-request-trace` from `RequestContext`
  - `Authorization` when downstream calls need end-user context
  - `x-tenant-key` (or derived) in multi-tenant mode
- Implement traits for clients to support mocking in tests.

Custom logic:
- Header propagation helpers that map `RequestContext` → outgoing request headers.
- Backoff/retry policies and timeouts per client.

---

## Events and Messaging (Now and Later)

Core abstraction (now):
- Implement the in-process Event Bus + Outbox/Inbox tables as per `@architecture/events-and-messaging.md`.
- Crates:
  - Serialization: `serde_json`
  - Backoff: `backoff` (exponential with jitter)
  - Scheduling: `tokio` tasks/timers
- You will:
  - Define `IntegrationEvent` shape with context propagation fields (`trace_id`, `tenant_id`, `user_id`).
  - Write to Outbox within the same DB transaction as state changes when possible.
  - Run a dispatcher task that reads pending Outbox rows and publishes (initially to local subscribers).
  - Implement Inbox for idempotent consumption; enforce `(event_id, consumer_name)` uniqueness.

RabbitMQ adapter (later, when needed):
- Crates:
  - `lapin` — AMQP 0-9-1 client (RabbitMQ)
  - `deadpool-lapin` — connection/channel pooling
- Approach:
  - Outbox dispatcher publishes to Rabbit exchanges; confirm delivery; update Outbox status.
  - Consumer: subscribe to queues, write Inbox row, call handler, ack/nack with retry/backoff.
  - Preserve `trace_id` and tenant/user metadata in message headers/body.

Alternatives (brokers):
- Kafka (`rdkafka`), NATS (`nats`), or Redis streams (`redis` crate) are viable; the abstraction keeps the domain code broker-agnostic.

Custom logic:
- Mapping domain events to integration events.
- Idempotent consumers and dead-letter handling policies.

---

## Background Jobs and Scheduling

Options:
- Lightweight: spawn `tokio` tasks for pollers/dispatchers; use cancellation signals on shutdown.
- Job framework: `apalis` (supports Postgres/Redis as backends) for durable job queues and retries.
- Scheduling: `tokio-cron-scheduler` for cron-like tasks (e.g., MV refresh, cleanups).

Custom logic:
- Define job payload types and handlers (idempotent).
- Observability: metrics for queue depth, oldest pending age, failure counts.

---

## API Documentation (Optional but Recommended)

Crates:
- `utoipa`, `utoipa-axum`, `utoipa-swagger-ui` or `rapidoc` static

Approach:
- Annotate handlers and DTOs to generate OpenAPI; serve docs at an internal route.

---

## Security Hardening

- CORS: `tower_http::cors::CorsLayer`
- TLS: terminate at ingress; use rustls in dev if needed
- Rate limit: `tower-governor`
- Body limits: set max JSON payload sizes
- Input validation: `validator` and custom checks in Application/Service layers
- Secrets: load from env/secret store; never log raw secrets/tokens

---

## Testing Strategy

- Unit tests: domain logic and repositories (with `sqlx::test` or testcontainers)
- Integration tests: spin up `axum::Router`, send requests with `tower::ServiceExt`
- HTTP client tests: `wiremock` crate to simulate downstream services
- DB: `testcontainers` or ephemeral Postgres; run migrations per test suite

Crates:
- `tokio` with `#[tokio::test]`
- `serial_test` (optional) for serialized DB tests
- `testcontainers` (optional)
- `wiremock` (for HTTP clients)

---

## Directory Layout (Recap)

Follow `@architecture/project-structure.md`. Key modules per service:
- `controller/http`: handlers map requests to app services
- `app_service`: orchestrates use cases and inter-service client calls
- `service`: domain services; owns business invariants
- `repository`: DB access via `sqlx`; one per table/aggregate
- `middlewares`: four middlewares aligned with your docs
- `utils/clients`: `reqwest`-based clients with header propagation
- `telemetry`: `tracing` setup and OTLP exporter (optional)
- `migrations`: SQL files; embedded with `sqlx::migrate!()`

---

## Suggested Dependencies (Cargo.toml excerpts)

```toml
[dependencies]
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
axum = "0.7"
tower = "0.5"
tower-http = { version = "0.5", features = ["trace", "cors", "compression", "request-id"] }
http = "1"
bytes = "1"

tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt", "json"] }
tracing-error = "0.2"
# OpenTelemetry (optional)
tracing-opentelemetry = "0.24"
opentelemetry = { version = "0.25", features = ["rt-tokio"] }
opentelemetry-otlp = "0.25"

serde = { version = "1", features = ["derive"] }
serde_json = "1"
validator = { version = "0.18", features = ["derive"] }
thiserror = "1"
anyhow = "1"
uuid = { version = "1", features = ["v4", "v7", "serde", "fast-rng"] }
time = { version = "0.3", features = ["serde", "parsing", "macros"] }

config = "0.14"
dotenvy = "0.15"

reqwest = { version = "0.12", features = ["json", "rustls-tls"] }
# Optional retry middleware for reqwest
reqwest-middleware = "0.3"
reqwest-retry = "0.3"
backoff = "0.4"

sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "uuid", "time", "json", "migrate"] }

# JWT options
openidconnect = "3"     # For OIDC + JWKS validation
jsonwebtoken = "9"      # For HS/RS local validation

# Caching (optional)
moka = { version = "0.12", features = ["sync"] }

# RabbitMQ (later)
lapin = { version = "2", features = ["native-tls", "rustls"] }
deadpool-lapin = "0.12"
```

Notes:
- Versions shown are indicative and may advance; pin to current stable in your `Cargo.toml`.
- Enable only the features you need to keep binary small.

---

## Where You Must Write Custom Logic

- Middlewares:
  - `request_trace`: header handling, ID generation, span enrichment
  - `verify_tenant`: token verification, `tenant_id` extraction, context injection
  - `validate_jwt`: OIDC/JWKS or HMAC verification, `AuthenticatedUser` extraction
  - `permission_check`: client call + decision with cache and policy (`fail_open` vs `fail_closed`)
- Context propagation:
  - `RequestContext` and `AppContext` structs and extractors (see `@architecture/context-propagation.md`)
  - Header propagation helpers for clients (trace, auth, tenant)
- Repository methods:
  - Explicit SQLx queries implementing table access patterns and tenancy filters
  - Soft-delete semantics and partial-unique constraint awareness
- Domain services:
  - Assessment assembly (static/dynamic), set assignment
  - Variant resolution (language/accessibility/bandwidth) — deterministic and auditable
  - Attempt lifecycle management, idempotent submissions
  - Scoring rules (objective items now; rubric/manual later)
  - Result aggregation and re-scoring
- Events:
  - Event shapes, mapping domain→integration, Outbox/Inbox persistence and dispatching
  - Idempotent consumers and retry/backoff policies
- Clients:
  - `permission`, `user` (or externalized equivalents) with header propagation and error mapping
- Errors:
  - `AppError` and mapping to HTTP problem details with `trace_id`

---

## Quick Start Checklist

1) Scaffold workspace and one service crate (`assessment`)
2) Add Axum router with the four middlewares (stubs first)
3) Add `tracing` init and `TraceLayer`; log JSON in dev/prod
4) Define `AppContext` and `RequestContext`; wire extractors
5) Add `sqlx` pool and a migration baseline; enable `sqlx::migrate!()`
6) Implement first repository (e.g., `question_repository`) with tenancy-aware reads
7) Implement one controller → app_service → service → repository flow
8) Add `reqwest` client skeleton and header propagation helper
9) Implement Outbox table and a simple in-process event bus; dispatcher task
10) Add OpenID Connect JWT validator or HMAC path; wire into `validate_jwt`

---

## If We Missed Anything

- gRPC (optional later): `tonic` for inter-service RPC (keep clients/servers in dedicated modules; still propagate headers/metadata)
- File/object storage: `aws-sdk-s3` or `object_store` if/when attachments are stored out-of-DB
- Full-text search: use Postgres `tsvector` + GIN as already planned
- Caching: in-memory `moka`; distributed `redis` if needed later
- Feature flags: `cfg(feature = "...")` to keep optional subsystems (broker, OTLP) swappable

This stack keeps the core minimal and explicit, aligns with your architecture, and cleanly separates framework glue from business logic. It gives you production-grade observability, correctness, and a clear path to add RabbitMQ and other infrastructure later without rewriting core code.


