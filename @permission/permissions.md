# Permissions: Model and Baseline Specification

This document defines the permission taxonomy, roles baseline, and enforcement rules for the Assessment application. It complements Keycloak’s coarse RBAC by specifying the fine-grained, domain-level permissions enforced in our backend.

---

## Goals and scope

Goals
- Provide a stable set of permission identifiers for service enforcement and UI gating.
- Define role-to-permission mappings as a baseline (overridable by policy).
- Specify scoping rules (tenant, resource ownership) and how they affect allow/deny decisions.

Non-goals
- Replacing Keycloak roles. We consume Keycloak for identity, SSO, and coarse roles.
- Prescribing storage or policy engine implementation details; these are service-internal.

---

## Terminology

- Resource: a domain entity (e.g., assessment, question_bank).
- Action: an operation on a resource (e.g., read, update, publish).
- Permission id: `resource:action`, e.g., `assessment:create`.
- Subject: the authenticated user (Keycloak `sub`).
- Tenant: tenant scope marker (from token `tenant_id`).
- Role/Group: authorization constructs owned by the Permission service (PDP). May be global or tenant-scoped.
- Coarse role (Keycloak): optional high-level capability from Keycloak (e.g., `author`). Not authoritative for fine-grained permissions.

Catalog governance
- Resources and actions are defined and versioned via service-owned migrations; they are not created or edited via public APIs.
- The canonical permission catalog is the source of truth for both UI gating and backend enforcement.

---

## Resource types and actions

Core resources
- `tenant`
- `assessment`
- `question_bank`
- `question`
- `submission`
- `review`
- `invitation`
- `user_profile` (view/update own profile; admin-only for others)

Common actions
- `create`, `read`, `read_list`, `read_list_associated`, `update_any`, `update_associated`, `delete_any`, `delete_associated` (soft), `destroy` (hard, restricted)
- Resource-specific: `publish`, `archive`, `assign`, `take`, `grade`, `view_results`

Notes
- `read_list`: list/search across all items the subject is authorized to see within tenant (typically admin/operator scope).
- `read_list_associated`: list/search only items associated with the subject (creator/owner/assignee/participant), used for creator or participant scopes.
- `*_any`: perform the action on any resource within tenant (subject to other policy constraints).
- `*_associated`: perform the action only on resources associated with the subject (owner/creator/assignee semantics defined per resource).
// Resource-specific actions may also use scoped variants where applicable:
- `publish_any` / `publish_associated`
- `archive_any` / `archive_associated`
- `view_results_any` / `view_results_associated`
- `grade_any` / `grade_associated`

---

## Permission identifiers

Notes
- Permission ids are algorithmically `resource:action`. These are stable identifiers.
- In multi-tenant mode, a tenant may optionally restrict the set of allowed permission ids via a whitelist managed by the PDP (tenant resource-actions).

Tenant
- `tenant:read`
- `tenant:update`
- `tenant:manage_roles`          # assign/remove coarse roles within tenant
- `tenant:manage_invitations`

Assessment
- `assessment:create`
- `assessment:read`
- `assessment:read_list`
- `assessment:read_list_associated`
- `assessment:update_any`
- `assessment:update_associated`
- `assessment:delete_any`
- `assessment:delete_associated`
- `assessment:publish_any`
- `assessment:publish_associated`
- `assessment:archive_any`
- `assessment:archive_associated`
- `assessment:assign`                  # assign assessment to participants/groups
- `assessment:view_results_any`
- `assessment:view_results_associated`

Question bank and question
- `question_bank:create`
- `question_bank:read`
- `question_bank:read_list`
- `question_bank:read_list_associated`
- `question_bank:update_any`
- `question_bank:update_associated`
- `question_bank:delete_any`
- `question_bank:delete_associated`
- `question:create`
- `question:read`
- `question:update_any`
- `question:update_associated`
- `question:delete_any`
- `question:delete_associated`

Submission and review
- `submission:take`                    # participant starts/completes submission
- `submission:read`                    # includes own and, where allowed, others'
- `submission:read_list`
- `submission:read_list_associated`
- `submission:update_associated`       # limited to autosave/submit flows by owner
- `submission:grade_any`
- `submission:grade_associated`
- `review:create`
- `review:read`
- `review:read_list`
- `review:read_list_associated`
- `review:update_any`
- `review:update_associated`
- `review:delete_any`
- `review:delete_associated`

Invitations
- `invitation:create`
- `invitation:read`
- `invitation:read_list`
- `invitation:read_list_associated`
- `invitation:delete_any`
- `invitation:delete_associated`

User profile
- `user_profile:read_self`
- `user_profile:update_self`
- `user_profile:read_any`
- `user_profile:update_any`

Dangerous operations (restricted)
- `*_ :destroy`                        # hard-delete variants reserved for system admins
- Superuser note: when a user is configured as a PDP superuser, all permission checks (including dangerous operations) return allow with `reason=superuser`. Use sparingly and audit decisions.

---

## Role baseline and mappings (coarse → fine-grained)

Important
- The Permission service (PDP) owns roles and groups used for fine-grained authorization. Keycloak roles below are coarse defaults and optional; they are not authoritative for fine-grained evaluation.

Roles (Keycloak; optional coarse defaults)
- `system_admin`
- `tenant_owner`
- `tenant_admin`
- `author`
- `reviewer`
- `participant`
- `auditor`
- `readonly`

Baseline mappings (illustrative defaults; enforce scoping below)

system_admin
- All permissions including `*:destroy` across tenants (restricted; typically not used in multi-tenant prod).

tenant_owner
- Tenant: read, update, manage_roles, manage_invitations
- Assessment: all except `*:destroy` (includes `update_any`, `delete_any`)
- Question bank/question: all except `*:destroy` (includes `update_any`, `delete_any`)
- Submission/review: read_list, read, grade_any, view_results_any
- Invitations: create, read, read_list, delete
- User profile: read_any, update_any

tenant_admin
- Tenant: read, manage_invitations
- Assessment: create, read, read_list, update_any, delete_any, publish_any, archive_any, assign, view_results_any
- Question bank/question: create, read, read_list, update_any, delete_any
- Submission/review: read_list, read, grade_any, view_results_any
- Invitations: create, read, read_list, delete_any
- User profile: read_any

author
- Assessment: create, read, read_list_associated, update_associated, delete_associated, publish_associated, archive_associated, view_results_associated
- Question bank/question: create, read, read_list_associated, update_associated, delete_associated
- Submission/review: read_list_associated, read, view_results

reviewer
- Review: create, read, update_associated, delete_associated
- Submission: read_list_associated, read, grade_associated
- Assessment: read, read_list_associated, view_results_associated

participant
- Submission: take, read (own), update_associated (own during window)
- Assessment: read (assigned), read_list_associated (own assigned)
- User profile: read_self, update_self

auditor
- Read-only across tenant resources (no write; includes read_list and view_results_any)

readonly
- Minimal read-only: assessment:read, read_list; question_bank/question: read; submission: read (where allowed)

---

## Scoping and ownership rules

- Tenant scope: all permissions are evaluated within `tenant_id` from the token; cross-tenant access is denied unless `system_admin`.
- Ownership:
  - Authoring: authors can update/delete assessments or question banks they created unless archived or published with a stricter policy.
  - Participation: participants can `submission:*` only for their own submissions.
  - Reviews: reviewers can act on reviews assigned to them or belonging to assessments they are authorized to grade.
- Assignment: `assessment:assign` is limited to `tenant_admin` and `tenant_owner`.
- Dangerous ops: `*:destroy` restricted to `system_admin` only.

These rules are enforced by service-level checks and data ownership models (e.g., `created_by`, `owner_id`, `tenant_id` columns).

---

## Enforcement model

- Inputs:
  - `AuthenticatedUser` (from JWT): `sub`, `tenant_id`, optional coarse roles
  - Route metadata: `(resource, action)` and optional resource id (forms permission id `resource:action`)
  - PDP-managed assignments: roles/groups associated to the user (looked up server-side)
  - Domain context: resource ownership and state (e.g., published, archived)
- Decision:
  - Check tenant consistency.
  - Evaluate membership across PDP roles and groups for `(resource:action)` (OR semantics: allow if present in any role or any group).
  - Apply ownership/state constraints (fine-grained policy) before allow.
  - Cache deterministic allows/denies for short TTL where safe.
- Deny by default; fail closed on policy evaluation errors unless explicitly configured otherwise.

---

## Change management

- Permission identifiers are versioned and backwards-compatible when feasible.
- Any addition/removal must:
  - Update this document.
  - Update service policy code and tests.
  - Coordinate UI gating and API docs.
- Role baseline is a default; tenant-specific overrides can be layered via policy storage if needed.

---

## See also

- `@architecture/keycloak-integration.md`
- `@architecture/middlewares.md`


