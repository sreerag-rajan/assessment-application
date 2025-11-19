# Architecture: Context and Propagation

This document defines the use of a strongly-typed context as the first argument across function boundaries, how it is constructed, what it contains, and how it is propagated through layers and inter-service calls.

---

## Goals and non-goals

Goals
- Provide a consistent, typed mechanism to carry cross-cutting request data (trace id, tenant, user, auth bearer, deadlines).
- Keep business logic explicit and testable while avoiding hidden globals.
- Standardize header propagation for inter-service calls.

Non-goals
- Replacing explicit domain inputs; ctx should not carry domain data.
- Mandating a specific framework; examples are generic and illustrative.

---

## Context split

- AppContext (global, immutable): configuration, pools/clients, feature flags. Constructed at startup and shared (Arc<AppContext>).
- RequestContext (per-request): trace id, tenant, user, auth bearer, deadline/cancellation. Built by middleware and passed as the first parameter to application code.

---

## Data structures (conceptual)

```rust
pub struct AppContext {
    pub config: AppConfig,
    pub db: DbPool,
    pub permission_client: Box<dyn PermissionClient + Send + Sync>,
    // ... other shared singletons/clients
}

pub struct TenantContext {
    pub tenant_id: String,
    pub claims: serde_json::Value, // optional, keep minimal
}

pub struct AuthenticatedUser {
    pub user_id: String,
    pub roles: Vec<String>,
    pub claims: serde_json::Value, // optional, keep minimal
}

pub struct RequestContext {
    pub trace_id: String,
    pub tenant: Option<TenantContext>,
    pub user: Option<AuthenticatedUser>,
    pub auth_bearer: Option<String>,            // raw bearer for downstream calls
    pub deadline: Option<std::time::Instant>,   // or CancellationToken
    // pub cancel: CancellationToken,           // optional
}
```

Rules
- Keep RequestContext immutable after creation; pass by reference (`&RequestContext`) and share via `Arc<RequestContext>` if needed across tasks.
- Do not place domain objects in ctx; keep it for cross-cutting data only.

---

## Construction

- Middleware builds RequestContext:
  - `request_trace`: sets or generates `trace_id`.
  - `verify_tenant` (multi-tenant): validates `x-tenant-key`, sets `tenant`.
  - `validate_jwt`: validates `Authorization` header, sets `user`, and preserves `auth_bearer` if required for downstream calls.
  - Optional: add `deadline`/`cancel` for timeouts/cancellation.
- Controller extracts `RequestContext` and passes it as the first argument into Application Services.

---

## Propagation rules

- Function signatures: `fn do_x(ctx: &RequestContext, app: &AppContext, input: X) -> Result<Y>`
- Layering:
  - Controller → App Service → Service → Repository; always thread `&ctx` through.
  - Only App Service may call inter-service clients, passing `&ctx` so headers propagate.
  - Repositories may read `tenant_id` for scoping but never mutate ctx.
- Inter-service calls must forward:
  - `x-request-trace` := `ctx.trace_id`
  - `Authorization` := `ctx.auth_bearer` (if present and needed)
  - `x-tenant-key` (or derived tenant header) when multi-tenant applies

---

## Cancellation and timeouts

- Include `deadline` (Instant) or a `CancellationToken` in `RequestContext`.
- Honor it at DB operations and network calls (e.g., `tokio::time::timeout`).

---

## Example usage (illustrative)

```rust
pub async fn get_question_bank(
    ctx: &RequestContext,
    app: &AppContext,
    bank_id: &str,
) -> anyhow::Result<QuestionBankDto> {
    tracing::info!(trace_id=%ctx.trace_id, bank_id, "fetching bank");

    // domain service composition (no external calls here)
    let bank = crate::service::question_bank_service::get_one(ctx, app, bank_id).await?;

    // app service layer may call other microservices using ctx for header propagation
    // app.permission_client.check(ctx, user_id, "banks:read").await?;

    Ok(bank.into())
}
```

---

## Clients

- Define a trait per client, with methods accepting `&RequestContext`:

```rust
#[async_trait::async_trait]
pub trait PermissionClient {
    async fn check(&self, ctx: &RequestContext, user_id: &str, permission: &str) -> anyhow::Result<bool>;
}
```

- Implement HTTP/gRPC clients that map `RequestContext` to headers.

---

## Testing

- Provide helpers `test_app_context()` and `test_request_context()` to construct minimal contexts.
- Mock clients via traits; inject into `AppContext` for application/service tests.

---

## Summary

- Always pass `RequestContext` as the first argument across layers.
- Keep it typed, small, and immutable.
- Use it to unify tracing, tenant scoping, auth, and header propagation—without smuggling domain data.


