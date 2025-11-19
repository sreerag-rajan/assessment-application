# Architecture: Project Structure

This document describes the repository and service structure for a Rust-based implementation of the Assessment application you outlined. It mirrors the conceptual style of `@concepts` and formalizes the four-layer architecture, internal/external routes, multi-service layout, and inter-service clients.

---

## Goals and non-goals

Goals
- Define a Rust-first project layout that cleanly supports three microservice-like services: `assessment`, `permission`, `user`.
- Enforce a strict 4-layer architecture per service: Controller → Application Service → Service Layer → Repository.
- Separate internal vs external routes and establish how cross-service calls are made via local `utils/clients` only from the Application Service layer.
- Support optional multi-tenancy and standard middlewares for tenant, auth (JWT), permission check, and request tracing.

Non-goals
- Choosing a single Rust web framework or DB crate. Examples mention Axum/Actix and SQLx/Diesel, but the structure stays neutral.
- Final API shapes for every endpoint. Those are defined by each service’s functional docs and controllers.

---

## High-level repository layout (Cargo workspace)

Use a single Cargo workspace to host all three services plus any shared crates. Each service can be built and deployed independently. A typical layout:

```
Backend/
  Cargo.toml               # [workspace] members = ["services/*", "shared/*"]
  @concepts/               # existing domain concept docs
  @architecture/           # architecture docs (this file and others)
  services/
    gateway/               # Traefik config lives in compose; optional custom gateway code lives here (future)
    assessment/
      Cargo.toml
      src/
        main.rs            # or bin/<name>.rs
        routes/
          external.rs
          internal.rs
        controller/
          http/            # HTTP handlers/glue (Axum/Actix, etc.)
          grpc/            # optional (Tonic) – if/when used
        app_service/       # orchestration for client-facing use cases + inter-service calls
        service/           # cohesive domain services (question_bank_service.rs, etc.)
        repository/        # database repositories (per table/module)
        models/
          entities.rs      # table models / domain entities
          dto.rs           # request/response DTOs cross layer boundary (if desired)
        middlewares/
          verify_tenant.rs
          validate_jwt.rs
          permission_check.rs
          request_trace.rs
        utils/
          clients/         # inter-service clients (user_client.rs, permission_client.rs, ...)
          config.rs
          errors.rs
        telemetry/
          tracing.rs       # tracing/logging setup and propagation
        migrations/        # if service owns its database schema (sqlx/diesel style)
    permission/
      ... same structure ...
    auth/                  # optional adapter/glue; Keycloak itself lives under infra/keycloak
      ... same structure (if added) ...
  shared/
    types/                 # shared DTOs/types (optional, keep minimal and stable)
    proto/                 # .proto files if using gRPC (optional)
    testing/               # shared testing helpers (feature-gated for dev/test only)
  infra/
    prometheus/
    grafana/
    loki/
    promtail/
    tempo/
    otel-collector/
    alertmanager/
    rabbitmq/
    keycloak/
```

Example workspace manifest (illustrative):

```toml
[workspace]
members = [
  "services/assessment",
  "services/permission",
  "services/user",
  # optional shared crates
  "shared/types",
]
resolver = "2"
```

---

## Microservice-like services

- There are three top-level services: `assessment`, `permission`, `user`. Treat them as independently deployable crates inside a single repo for convenience and consistency.
- Each service exposes its own external API. Internal communications between services happen via clients under `utils/clients` in the calling service.
- If this repository needs to integrate with external user/permission systems later, replace the local clients (or their configuration) rather than touching the layers across the codebase.

---

## Four-layer architecture (per service)

1) Controller layer
- Responsibility: Translate transport-specific requests (HTTP/gRPC) into application inputs, and translate outputs back into responses.
- Contains: Web framework glue (routes, extractors, response mappers). No business logic beyond request/response mapping and basic validation.
- Protocols: HTTP lives under `controller/http`, gRPC under `controller/grpc`. The rest of the system is protocol-agnostic.
- External vs Internal routes are declared under `routes/` (see below).

2) Application Service layer
- Responsibility: First layer of business logic and client-facing orchestration. Shapes data per client needs, composes multiple domain services, and is the only layer allowed to make cross-service calls.
- Cross-service calls: Use `utils/clients` from here (never below). This allows isolation of inter-service concerns.
- Output: Returns results to controllers as DTOs tailored for endpoints. Does not talk to the DB directly.

3) Service layer (domain services)
- Responsibility: Cohesive, service-determined logic, independent of client shaping. Each module focuses on its own bounded concern (e.g., `question_bank_service`, `assessment_service`).
- Composition: May call other services in this same layer (within the same crate) but does not call other microservices. Uses repositories for persistence.
- Purity: Avoid coupling to transport concerns or external APIs.

4) Repository layer
- Responsibility: The only layer allowed to read/write the database. One repository per table or aggregate.
- Standard methods (per repository):
  - `create`, `create_bulk`
  - `update`, `update_bulk`
  - `destroy` (soft delete), `destroy_bulk`
  - `delete` (hard delete), `delete_bulk`
  - `find_one`, `find_all`, `find_all_paginated`
- Swapability: If the database technology changes, changes should be localized here. Use traits for repository interfaces to aid testing and future swaps.

Allowed dependencies (directionality)
- Controller → Application Service → Service → Repository
- Application Service → utils/clients (for inter-service communication)
- Controller may depend on middlewares and routing; middlewares do not call repositories directly.

---

## Routes: external vs internal

- `routes/external.rs`: Endpoints exposed to the outside world (e.g., through an API gateway). Typically protected by `validateJWT`, `permissionCheck` (as required), and `requestTrace`. Multi-tenant enforcement may apply via `verifyTenant`.
- `routes/internal.rs`: Endpoints meant for service-to-service communication. In this design, you do not need these initially because cross-service access should be done via `utils/clients` that target the other service’s Application Service functions. Keep this split ready for future needs.
- Controllers referenced by routes live under `controller/http` (or `controller/grpc` if applicable). Each route maps to a controller function which delegates to an Application Service function.

---

## Inter-service communication

- Location: `utils/clients` inside the calling service.
- Transport: HTTP or gRPC. Start with HTTP (Axum/Reqwest or Actix/awc), switch to gRPC (Tonic) later if needed. Keep a trait per client for easy mocking in tests.
- Propagation: Always forward `x-request-trace` to maintain correlation. When relevant, forward `Authorization` (downstream calls that require user context) and `x-tenant-key` if multi-tenant applies.
- Only Application Service may use these clients. Lower layers must not import `utils/clients`.

---

## Models and DTOs

- `models/entities.rs`: Domain entities and persistence models. Keep DB-specific annotations (e.g., Diesel derive) in the repository layer or entity definitions if necessary.
- `models/dto.rs`: Optional DTOs for crossing layer boundaries, especially Controller ↔ Application Service. Prefer clearly named types that make transformations explicit.

---

## Middlewares

The following middlewares are standard and live under `middlewares/` in each service:
- `verify_tenant`: active only when multi-tenancy is enabled via environment configuration; injects `tenant` into the request context.
- `validate_jwt`: authenticates the user; injects `user` into the request context.
- `permission_check`: optional; depends on `validate_jwt`; validates permissions via the `permission` service client.
- `request_trace`: ensures every request has a trace id; attaches to request context and outgoing calls.

See the dedicated Middlewares document for full behavior and configuration.

---

## Database and migrations

- Each service can own its schema and migrations (preferred for clear boundaries). Place SQLx or Diesel migrations under `services/<svc>/migrations/`.
- Repositories define the DB access; do not reach the DB from any other layer.
- Consider feature flags for DB backends (e.g., `postgres`, `sqlite`) so the repository implementations can be swapped with minimal changes.

---

## Configuration and environments

- Keep config loaders under `utils/config.rs`. Use environment variables for toggles:
  - `IS_MULTI_TENANT=true|false`
  - `AUTH_JWKS_URL`, `AUTH_ISSUER`, `AUTH_AUDIENCE`
  - `<SERVICE>_BASE_URL` for inter-service clients
  - DB connection strings per service
- Parse once at startup; inject structured config into the app state.

---

## Telemetry (logging/tracing)

- Initialize tracing in `telemetry/tracing.rs`. Include request id from `request_trace` middleware in all logs.
- Propagate `x-request-trace` to downstream services and log it for correlation.

---

## Example: repository trait and implementation (illustrative)

```rust
// app-facing trait in repository/mod.rs
pub trait QuestionBankRepository {
    fn find_one(&self, id: &str) -> anyhow::Result<Option<QuestionBank>>;
    fn find_all_paginated(&self, page: u32, per_page: u32) -> anyhow::Result<Vec<QuestionBank>>;
    fn create(&self, bank: NewQuestionBank) -> anyhow::Result<QuestionBank>;
    fn update(&self, id: &str, changes: UpdateQuestionBank) -> anyhow::Result<QuestionBank>;
    fn destroy(&self, id: &str) -> anyhow::Result<()>; // soft delete
    fn delete(&self, id: &str) -> anyhow::Result<()>;  // hard delete
}
```

You can provide a SQLx or Diesel-backed struct that implements this trait and is wired via dependency injection into the Service layer.

---

## Example: Axum router skeleton (illustrative)

```rust
pub fn external_router(state: AppState) -> axum::Router {
    use axum::{routing::get, Router};
    Router::new()
        .route("/v1/question-banks/:id", get(controller::http::banks::get_one))
        .layer(middlewares::request_trace::layer())
        .layer(middlewares::verify_tenant::layer(state.config.clone()))
        .layer(middlewares::validate_jwt::layer(state.auth.clone()))
        // permission check can be applied per-route or per-scope
        .with_state(state)
}
```

---

## Testing strategy

- Unit tests: per module (Service, Repository, Clients). Clients use trait-based interfaces to allow mocking in Application Service tests.
- Integration tests: spin up the HTTP layer for controllers; use ephemeral DB or test containers for repository integration.
- Contract tests (optional): validate inter-service clients against local mock servers or shared API schemas.

---

## Summary of layer rules

- Controller: protocol glue only; calls Application Service.
- Application Service: composes domain services for client use cases; only layer allowed to call inter-service clients.
- Service: coherent domain logic; calls repositories; does not call external services.
- Repository: only DB access point; CRUD and queries per table/aggregate.

---

## See also

- `@architecture/middlewares.md` for middleware responsibilities and ordering.
- `@architecture/context-propagation.md` for RequestContext/AppContext patterns and header propagation rules.
- `@architecture/events-and-messaging.md` for event taxonomy, outbox/inbox reliability, and broker adapters.
- `@architecture/keycloak-integration.md` for identity, OIDC, and coarse RBAC via Keycloak.
- `@architecture/permission-service.md` for centralized authorization (PDP) and evaluate API used by services.
 - `@architecture/gateway-traefik.md` for gateway routing and Compose label patterns.

