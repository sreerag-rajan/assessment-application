# Tenancy Model (Toggleable Multi-Tenancy)

This service supports a toggleable multi-tenant model using a shared Postgres schema. When enabled via `IS_MULTI_TENANT=true`, requests are scoped to a `tenant_id` extracted from a verified JWT in a request header. When disabled, the middleware is a no-op and the app behaves as single-tenant.

---

## Toggle and middleware

- Env flag: `IS_MULTI_TENANT=true|false`
- Middleware behavior:
  - false: no tenant checks; code operates as single-tenant; `tenant_id` fields are unused/NULL.
  - true: validate JWT (signature, issuer, audience). Extract `tenant_id` claim and inject into request context.
- Header and JWT:
  - Transport header: e.g., `Authorization: Bearer <jwt>`
  - Claim: `tenant_id` (string). Name can be configured later if needed.

---

## Data scoping rules

- Ownership and visibility
  - Global resources: `tenant_scope="global"` (no `tenant_id`). Readable by all tenants. Writes restricted to platform admins (RBAC later).
  - Tenant-owned resources: `tenant_scope="tenant"` with `tenant_id`.
  - Reads (when multi-tenant): tenant sees (global ∪ tenant-owned).
  - Writes: default to tenant-owned; global writes are admin-only.
- When single-tenant:
  - All data is effectively global; `tenant_id` ignored.

---

## Affected domain entities (examples)

- Questions: global or tenant-owned; versions preserve tenant scope. Variants/attachments inherit scope.
- Question Banks: global or tenant-owned; membership references visible question versions only.
- Assessments: tenant-owned (write). May reference global questions/banks; attempts inherit `tenant_id`.
- Assessment Questions (mappings): inherit `tenant_id` via assessment_version.
- Attempts and Events: carry `tenant_id`.
- Scoring and Results: tenant-scoped; all aggregations and re-scoring jobs scoped by `tenant_id`.

---

## Persistence and safety

- Schema: add `tenant_id` to tenant-owned tables. Keep NULL for global rows.
- Indexing and uniqueness:
  - Composite uniqueness: `(tenant_id, natural_key)` as needed.
  - Include `tenant_id` in query filters and cache keys.
- Defense-in-depth (optional for v0): Postgres Row-Level Security (RLS) policies keyed on `tenant_id`.

---

## Caching, logs, and exports

- Caches/keys: include `tenant_id` to avoid cross-tenant bleed.
- Metrics and audit logs: include `tenant_id`.
- Export/import: support per-tenant bundles; global content export requires admin privileges.

---

## Failure modes and defaults

- Missing/invalid JWT when required: 401/403.
- Missing `tenant_id` claim in multi-tenant mode: 400/403 per policy.
- Attempt to mutate global content without admin: 403.
- In single-tenant mode: middleware passes through; no scoping applied.

---

## Example (pseudo)

Request → Middleware:
1) If `IS_MULTI_TENANT=false`: `next()`
2) Else: verify JWT → extract `tenant_id` → attach to context → `next()`

Repository pattern:
- Read: `WHERE (tenant_id = $ctx.tenant_id OR tenant_id IS NULL)`
- Write tenant-owned: set `tenant_id = $ctx.tenant_id`
- Write global: admin-only pathway


