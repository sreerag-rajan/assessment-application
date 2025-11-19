# Architecture: Permission Service (PDP)

This document defines the dedicated Permission service (policy decision point, PDP) used by all backend services to evaluate authorization decisions. Keycloak is used strictly for identity (OIDC, MFA, users). The PDP owns the authorization model: resources, actions, permission ids (`<resource>:<action>`), optional resource hierarchy, tenant-aware catalogs, roles and groups (optionally tenant-scoped), and policy evaluation.

The service follows the same four-layer architecture (Controller → Application Service → Service → Repository) and uses the universal logging/tracing, request correlation, and propagation rules described elsewhere in this repository.

---

## Goals and non-goals

Goals
- Central place to evaluate “Can user U in tenant T perform action A on resource R [id=rid]?”
- Support tenant-specific custom roles and groups, and permission bundles, without changing application code.
- Enable fine-grained, resource-aware checks (ownership, assignment, state) and short-lived caching in callers.

Non-goals
- User authentication and lifecycle (handled by Keycloak).
- Replacing app-side data ownership checks (tenant/resource association still validated in the domain service).

---

## Architecture alignment

- Four-layer architecture per `@architecture/project-structure.md`.
- Logging/telemetry and trace propagation per `@architecture/logging-telemetry.md`.
- Standard middlewares and contracts per `@architecture/middlewares.md`.

---

## Integration at a glance

- Tokens: Services validate JWTs offline (JWKS) and extract `sub` (user id) and `tenant_id`.
- Evaluate: Services call the PDP to evaluate permissions using those identities; PDP returns { allow | deny }.
- Caching: Services may cache PDP results for a short TTL (e.g., 30–120s) keyed by `(tenant_id, user_id, resource, action, resource_id?)`.

---

## API surface (minimal v1)

Evaluation (internal-to-internal use)
- POST /v1/permissions/evaluate            // internal: used by middlewares/servers, not exposed publicly

Request (example)
```json
{
  "tenantId": "t-123",
  "userId": "u-456",
  "resource": "assessment",
  "action": "create",
  "resourceId": null,
  "context": {
    "traceId": "abc-123"
  }
}
```

Response
```json
{
  "allow": true,
  "reason": "role:tenant_admin|group:<name>|superuser",
  "ttlSeconds": 60
}
```

Batch evaluation (optional)
- POST /v1/permissions/evaluate-batch
- Accepts an array of evaluation items; returns results in order. Useful for UI gating.

Catalog management
- Resources and actions are created/edited exclusively via migrations owned by this service. There are no external APIs to create or edit resources/actions.
- Permission identifiers are canonical strings in the form `<resource>:<action>` (e.g., `assessment:create`). This catalog is the product’s “law” and drives UI gating and backend enforcement.

Administration (tenant-aware where applicable)
- Roles: CRUD; roles may be global (no tenant) or tenant-scoped (`tenant_id` set). Map role → permission ids.
- Groups: CRUD; groups may be global or tenant-scoped. Map group → permission ids.
- User assignments: associate users (external UUIDs) to roles and/or groups. No direct user→permission assignment in v1.
- Tenant resource-actions (optional when multi-tenant is enabled): maintain the set of allowed `<resource>:<action>` within a tenant.

Query APIs
- GET  /v1/catalog/resource-actions                      // all `<resource>:<action>`
- GET  /v1/catalog/resource-actions?tenantId=T            // tenant-allowed resource-actions (if enabled)
- GET  /v1/roles                                          // list roles (optionally filter by tenantId)
- GET  /v1/groups                                         // list groups (optionally filter by tenantId)
- GET  /v1/roles/{id}/permissions                         // permission ids for a role
- GET  /v1/groups/{id}/permissions                        // permission ids for a group
- GET  /v1/users/{userId}/permissions?tenantId=T          // consolidated permissions across roles/groups

Notes
- Permission identifiers come from the service-owned catalog and are documented in `@permission/permissions.md`.
- PDP should not trust caller-provided tenant membership blindly; rely on app-side tenant checks and signed caller identity. Evaluate only the permission logic.

---

## Data model (concise)

- tenants(id, name, status)                                             // if multi-tenant mode is enabled
- resources(id, key, parent_id?, description)                           // self-referencing hierarchy is allowed
- actions(id, key, description)
- resource_actions(id, resource_id, action_id, permission_key)          // permission_key = "<resource>:<action>"
- tenant_resource_actions(tenant_id, resource_action_id)                // optional: whitelists resource-actions per tenant
- roles(id, name, tenant_id?)                                           // tenant_id nullable → global role
- groups(id, name, tenant_id?)                                          // tenant_id nullable → global group
- role_permissions(role_id, resource_action_id)
- group_permissions(group_id, resource_action_id)
- user_roles(user_id, role_id)                                          // user_id is external UUID; tenant implied by role
- user_groups(user_id, group_id)                                        // user_id is external UUID; tenant implied by group
// v1: no direct user→permission mapping; deny direct grants

Resource-awareness sources
- The PDP evaluates resource-aware rules either:
  - by querying service-owned read models via a thin adapter (preferred), or
  - by applying caller-provided hints validated by signatures (advanced), or
  - by allowing the assessment service to perform final ownership checks after PDP returns allow (simplest).

Recommended division of responsibility
- PDP: static policy (role/permission) + high-level resource rules you centralize.
- Domain service: authoritative data checks (tenant boundary, ownership, assignment, state).

---

## Decision semantics (v1)

- Deny-by-default: if a permission is not granted via any role or group, the decision is deny.
- Allow if any: if a permission id is present in any role OR any group associated to the user (within the relevant tenant scope when applicable), the decision is allow.
- No explicit deny lists in v1: we do not model negative permissions. Future versions may add explicit deny with clear precedence rules.
- Superuser (God mode): if the user is configured as a superuser, allow unconditionally for any `<resource>:<action>` (including future additions) and across tenants if configured as global. The decision `reason` will be `superuser`.

---

## Middleware and caller contract

- Caller (service) responsibilities:
  - Validate JWT; extract `tenant_id`, `sub`.
  - Determine required `(resource, action)` from the route, which forms the permission id `<resource>:<action>`.
  - Optionally provide `resource_id`.
  - Call PDP; respect `ttlSeconds` for caching.
  - Regardless of allow, still enforce tenant/resource association in domain code (defense in depth).

- PDP behavior:
  - Deny-by-default.
  - Deterministic decisions where possible; return small payloads with clear reasons (for audit).
  - Emit decision logs with `traceId`, `tenant_id`, `user_id`, `(resource, action)`, `resource_id`, `allow`.

---

## Operational notes

- Stateless HTTP service; horizontally scalable.
- Short in-memory cache (e.g., last 1–5 minutes) is optional on PDP to absorb spikes.
- Audit logs: append-only decision logs for compliance and debugging.
- Backups: treat role/permission assignments as configuration data—backup regularly.

Configuration: superuser provision
- `PERMISSION_SUPERUSER_IDS`: comma-separated list of user UUIDs who are granted global superuser powers (all permissions, all tenants).
- Optional (future): `PERMISSION_SUPERUSER_SCOPE=global|tenant` with a default of `global`. If `tenant`, superuser effect may be constrained by tenant context.
Security guidance
- Keep the superuser list minimal and tightly controlled. Log every superuser decision with `reason=superuser` and `traceId` for audit.

---

## See also

- `@architecture/keycloak-integration.md` (identity, tokens, protocol mappers)
- `@architecture/middlewares.md` (how `permission_check` calls PDP)
- `@permission/permissions.md` (canonical permission ids)
- `@architecture/project-structure.md` (four-layer architecture per service)
- `@architecture/logging-telemetry.md` (structured logging, tracing, and propagation)


