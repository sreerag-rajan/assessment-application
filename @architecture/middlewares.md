# Architecture: Middlewares

This document specifies the standard middlewares used across services, their responsibilities, ordering, configuration, and request context contracts. These middlewares apply to HTTP and can be adapted to other transports.

---

## Goals and non-goals

Goals
- Ensure every request is traceable end-to-end via a stable request trace id.
- Provide optional multi-tenancy enforcement and context injection.
- Authenticate users via JWT, attach decoded identity to the request context.
- Optionally enforce permissions using a centralized `permission` service.

Non-goals
- Defining the complete RBAC model. This doc only describes the enforcement hook and expected inputs/outputs.
- Choosing a single framework (Axum/Actix). Examples are illustrative; contracts are framework-agnostic.

---

## Common contracts

Headers
- `x-request-trace`: request correlation id (string). Generated if absent.
- `x-tenant-key`: tenant token/header used when `IS_MULTI_TENANT=true`.
- `Authorization`: `Bearer <jwt>` for user authentication.

Request context (extensions)
- `RequestTraceId` (string/uuid): Always present after `request_trace` middleware.
- `TenantContext` (struct): Present when `IS_MULTI_TENANT=true` and verification succeeds; otherwise absent. Example fields: `tenant_id: String`, `claims: serde_json::Value`.
- `AuthenticatedUser` (struct): Present when `validate_jwt` succeeds; fields like `user_id: String`, `roles: Vec<String>`, raw claims if needed.

Error shape (illustrative)
```json
{
  "error": {
    "code": "UNAUTHORIZED|FORBIDDEN|BAD_TENANT|INVALID_TOKEN|MISSING_HEADER|INTERNAL",
    "message": "Human-readable summary",
    "trace_id": "abc-123"
  }
}
```

Downstream propagation
- Always forward `x-request-trace` in all inter-service calls.
- Forward `Authorization` for calls that need end-user context (Application Service layer only).
- Forward `x-tenant-key` if relevant in multi-tenant mode.

---

## Middleware ordering

Recommended order for protected external routes:
1. `request_trace`
2. `verify_tenant` (no-op if single-tenant mode)
3. `validate_jwt` (or optional variant for public endpoints)
4. `permission_check` (only where permissioned access is required)

Internal routes (if used) can tailor the stack; at minimum, use `request_trace` for correlation.

---

## RequestTraceMiddleware

Purpose
- Guarantee that every request has a stable correlation id for logs and inter-service calls.

Behavior
- If `x-request-trace` header exists, use it; else generate a UUIDv4 (or ULID) and attach it.
- Store the value in request extensions as `RequestTraceId`.
- Add the same id to the logging context for all logs on the request path.
- Always forward to downstream service calls as `x-request-trace`.

Failure modes
- None; this middleware never rejects a request.

---

## VerifyTenantMiddleware (multi-tenant only)

Purpose
- Validate the tenant context when `IS_MULTI_TENANT=true`. Attach `TenantContext` for downstream use.

Inputs
- `IS_MULTI_TENANT=true|false`
- `x-tenant-key` header (required when multi-tenant is enabled)
- Verification method: JWT (preferred via JWKS) or HMAC token. Configuration keys below.

Behavior
- If `IS_MULTI_TENANT=false`: no-op, proceed.
- If `IS_MULTI_TENANT=true`:
  - Read `x-tenant-key`; if missing → 401 Unauthorized.
  - Verify and decode. Extract at minimum a stable `tenant_id`. Additional claims may be attached.
  - Inject `TenantContext { tenant_id, claims }` into the request extensions.

Configuration (illustrative)
- `IS_MULTI_TENANT=true|false`
- `TENANT_JWKS_URL` or `TENANT_HMAC_SECRET`
- Optional: `TENANT_ISSUER`, `TENANT_AUDIENCE`, `TENANT_REQUIRED_CLAIMS`

Failure modes
- 401 on missing/invalid token; 422 on expired; 403 if tenant disabled (if such a claim exists); include `trace_id` in errors.

---

## ValidateJWTMiddleware (authentication)

Purpose
- Authenticate the user using a Bearer JWT and attach `AuthenticatedUser` to request context.

Inputs
- `Authorization: Bearer <jwt>` header
- `AUTH_JWKS_URL`, `AUTH_ISSUER`, `AUTH_AUDIENCE` (for signature and claim validation)

Behavior
- Parse and validate JWT: signature, issuer, audience, exp, nbf as applicable.
- On success, attach `AuthenticatedUser { user_id, roles, claims }` to request extensions.
- On failure, return 401 with `trace_id` included.

Variants
- Optional auth: For public endpoints, a variant may attach `None` on absence and validate on presence, never hard-failing. Use with caution.

---

## PermissionCheckMiddleware (authorization)

Purpose
- Enforce permissions/authorization for endpoints that require specific rights.

Dependencies
- Requires `AuthenticatedUser` from `validate_jwt` (i.e., must run after it).
- Calls the Permission service (PDP) via a client under `utils/clients/permission_client.rs`. Do not call Keycloak on the hot path.

Inputs
- A route-level descriptor: either a `permission_id` string (`resource:action`) or a pair `(resource, action)` that the middleware reads from route metadata.
- Optional policy: `fail_open=false|true` (default false). If the permission service is unreachable, fail-closed by default.

Behavior
- Extract `user` from request context; if missing → 401.
- Evaluate permission via the internal PDP endpoint (`/v1/permissions/evaluate`). The PDP uses OR semantics across the user’s roles and groups and denies by default when no grants are found. Consider caching recent allows/denies with TTL.
- On deny or evaluation failure (depending on `fail_open`): return 403 with `trace_id`.
- On allow: continue to the handler.

Propagation
- Forward `x-request-trace`, `Authorization`, and `x-tenant-key` (if present) to the permission service call.

Notes
- The set of valid `(resource, action)` pairs comes from the PDP’s catalog (defined via migrations). Services should only request permissions that exist in the catalog.
- The PDP may return an allow with `reason=superuser` when the calling `user_id` is configured as a superuser. Treat it as a normal allow (the middleware does not need any special handling beyond logging the reason as returned).

---

## Binding examples (illustrative)

Axum (example)
```rust
let external = axum::Router::new()
    .route("/v1/banks/:id", get(controller::http::banks::get_one))
    .layer(middlewares::request_trace::layer())
    .layer(middlewares::verify_tenant::layer(config.clone()))
    .layer(middlewares::validate_jwt::layer(auth.clone()))
    // permission middleware can be added per route/scope with metadata
    .with_state(app_state);
```

Actix Web (example)
```rust
App::new()
    .wrap(middlewares::request_trace::ActixLayer)
    .wrap(middlewares::verify_tenant::ActixLayer::new(config.clone()))
    .wrap(middlewares::validate_jwt::ActixLayer::new(auth.clone()))
    .service(
        web::scope("/v1")
            .wrap(middlewares::permission_check::ActixLayer::for("banks:read"))
            .route("/banks/{id}", web::get().to(controller::http::banks::get_one))
    );
```

---

## Configuration keys (suggested)

- Core
  - `IS_MULTI_TENANT=true|false`
  - `RUST_LOG=info,app=debug` (standard Rust logging filter)

- Tenant verification
  - `TENANT_JWKS_URL` (preferred) or `TENANT_HMAC_SECRET`
  - `TENANT_ISSUER`, `TENANT_AUDIENCE` (optional/if used)

- Auth (JWT)
  - `AUTH_JWKS_URL`
  - `AUTH_ISSUER`
  - `AUTH_AUDIENCE`

- Permission service
  - `PERMISSION_SERVICE_BASE_URL`
  - `PERMISSION_CACHE_TTL_SECONDS` (optional)
  - `PERMISSION_FAIL_OPEN=false` (default false)

- Tracing
  - `REQUEST_TRACE_HEADER=x-request-trace` (override only if necessary)

---

## Security and reliability notes

- Always validate JWT signature and critical claims; use short-lived tokens where possible.
- Treat tenant validation separately from user auth; both may be required in multi-tenant deployments.
- Permission evaluation should be deterministic and cacheable; prefer fail-closed to avoid privilege escalation.
- Never log raw tokens. Log `trace_id`, `tenant_id`, and stable `user_id` only.
- Rate-limit internal and external routes separately if needed; prefer circuit breakers around inter-service calls.

---

## Where to use which middleware

- External routes: `request_trace` → `verify_tenant` (if multi-tenant) → `validate_jwt` → `permission_check` (where needed).
- Public endpoints (e.g., health, landing): `request_trace` only; optionally `verify_tenant` if behavior depends on tenant.
- Internal routes (future): at least `request_trace`; add tenant/auth/permission per internal policy.

---

## See also

- `@architecture/context-propagation.md` for the `RequestContext` and `AppContext` design and how middleware-populated data (trace id, tenant, user, bearer) is propagated across layers and inter-service calls.
- `@architecture/keycloak-integration.md` for Keycloak setup, token claims, and env configuration used by `validate_jwt`.
- `@architecture/permission-service.md` for the PDP API and caller responsibilities.

