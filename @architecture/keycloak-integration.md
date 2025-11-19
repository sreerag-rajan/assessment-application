# Architecture: Keycloak Integration

This document specifies how we use Keycloak for authentication, user lifecycle, and coarse-grained RBAC, and how it integrates with our services and middlewares. It also draws the boundary with our domain authorization model, which remains in the backend.

---

## Goals and non-goals

Goals
- Centralize identity, SSO, MFA, and user lifecycle in Keycloak.
- Use Keycloak roles and attributes to supply coarse-grained RBAC and multi-tenant context to services.
- Keep fine-grained, domain-specific authorization in our backend (assessment ownership, per-resource rules).
- Provide a reproducible configuration for local development via Docker Compose.

Non-goals
- Replacing domain authorization or permission evaluation inside the app/services.
- Detailed UI click-paths for Keycloak admin; we focus on the configuration model and integration points.

---

## What Keycloak is responsible for

- Authentication: OpenID Connect (OIDC) login, tokens (ID/Access/Refresh), sessions.
- SSO and MFA: optional MFA policies, remember-me, password reset flows.
- User management: users, groups, attributes, credential policies.
- Coarse-grained RBAC: realm/client roles representing high-level capabilities (optional).
- Token issuance and claims mapping: roles, user attributes, and tenant markers included in JWTs.

## What remains in our backend

- Fine-grained authorization for domain resources:
  - Ownership checks (e.g., user can update only their own assessment within tenant).
  - Resource-scoped permissions (e.g., `assessment:publish` for a specific assessment).
  - Audit, policy overrides, and temporary grants tailored to business rules.
- Permission middleware uses user identity, roles, and tenant context from tokens but authorizes via our own policy model.

---

## Scope in this project

- We use Keycloak for identity only (OIDC, SSO/MFA, user lifecycle). We do not call Keycloak on hot paths for authorization checks.
- Authorization decisions are made by our Permission service (PDP). See `@architecture/permission-service.md`.
- Access tokens should carry only what we need for identity and scoping:
  - `sub` (user id), `tenant_id` (via mapper), optional minimal coarse roles.
  - Services validate tokens offline via JWKS and then call the PDP when a protected endpoint is hit.

Notes
- The PDP owns fine-grained roles and groups (optionally tenant-scoped) and their permission mappings. Keycloak roles are coarse and optional; they are not authoritative for fine-grained authorization. In v1, there are no direct user→permission grants; permissions are conferred via roles and/or groups.

---

## Multi-tenancy model

Recommended default: single realm (e.g., `assessment`) with tenant context carried in user attributes and/or groups.

- Tenants as groups: each tenant is a top-level group; users are members of one or more tenant groups.
- `tenant_id` attribute: set on the user (or group) and mapped to tokens via a protocol mapper.
- Token contains:
  - `sub` (stable user id)
  - `realm_access.roles` (coarse roles)
  - `tenant_id` (custom claim via mapper) or `tenants` if multi-tenant membership is needed
- Alternative (heavier ops): realm-per-tenant. Use only if you need strict IdP config isolation and accept higher operational overhead.

---

## Realm and clients

Realm
- Name: `assessment`
- Keys: managed by Keycloak; rotate per your security policy.
- Events: enable login/admin events for audit (see Events).

Clients
- `frontend` (public): SPA/public client for browser auth flows.
- `backend-api` (confidential or bearer-only): used for API audience and token validation.

Protocol mappers (add to `backend-api` and/or realm)
- Roles: include `realm_access.roles` in Access Token (default).
- `tenant_id`: map user attribute `tenant_id` to a token claim `tenant_id` (string).
- Optional: `preferred_username`, `email_verified`, custom flags.

Roles (realm roles; coarse)
- `system_admin`, `org_owner`, `org_admin`, `author`, `reviewer`, `participant`, `auditor`, `readonly`
- These are coarse capabilities; mapping to fine-grained permissions is done in our backend policy.

---

## Token and discovery endpoints

- Issuer: `AUTH_ISSUER` = `<keycloak-base>/realms/assessment`
- JWKS: `AUTH_JWKS_URL` = `<issuer>/protocol/openid-connect/certs`
- OIDC Discovery: `<issuer>/.well-known/openid-configuration`
- Audience: `AUTH_AUDIENCE` = `backend-api` (the API client id)

The backend validates Access Tokens offline via JWKS and extracts at minimum: `sub`, `email`, `preferred_username`, `realm_access.roles`, and `tenant_id`.

---

## Backend integration (Rust)

Configuration keys (env)
- `AUTH_ISSUER`
- `AUTH_JWKS_URL`
- `AUTH_AUDIENCE`

JWT validation (illustrative Rust snippet)

```rust
pub struct AuthConfig {
    pub issuer: String,
    pub jwks_url: String,
    pub audience: String,
}

pub struct AuthenticatedUser {
    pub user_id: String,            // sub
    pub roles: Vec<String>,         // realm_access.roles
    pub tenant_id: Option<String>,  // custom claim
    pub raw_claims: serde_json::Value,
}

// Pseudocode: validate JWT via JWKS, verify iss/aud/exp, and extract claims
pub fn validate_and_decode(token: &str, cfg: &AuthConfig) -> anyhow::Result<AuthenticatedUser> {
    // 1) Fetch and cache JWKS from cfg.jwks_url
    // 2) Verify signature and claims: iss == cfg.issuer, aud contains cfg.audience, exp/nbf
    // 3) Extract fields: sub, realm_access.roles, tenant_id (custom), preferred_username/email
    // 4) Return AuthenticatedUser
    #![allow(unused)]
    unimplemented!()
}
```

Middlewares (see `@architecture/middlewares.md`)
- `request_trace`: always first for correlation id.
- `verify_tenant`: optional; in Keycloak model we rely on `tenant_id` claim, but this middleware can still enforce presence/format.
- `validate_jwt`: uses the config above to validate tokens and attach `AuthenticatedUser`.
- `permission_check`: calls our permission logic/service using `AuthenticatedUser` and route metadata (resource/action).

Performance
- Prefer offline JWT validation via cached JWKS.
- Keep token lifetimes short; refresh in the frontend as needed.

---

## Local development: Docker Compose

Add Keycloak and its Postgres to local Compose for reproducible dev.

```yaml
services:
  keycloak-db:
    image: postgres:16
    environment:
      POSTGRES_DB: keycloak
      POSTGRES_USER: keycloak
      POSTGRES_PASSWORD: keycloak
    volumes:
      - keycloak_data:/var/lib/postgresql/data

  keycloak:
    image: quay.io/keycloak/keycloak:26.0
    command: start --hostname-strict=false
    environment:
      KC_DB: postgres
      KC_DB_URL: jdbc:postgresql://keycloak-db:5432/keycloak
      KC_DB_USERNAME: keycloak
      KC_DB_PASSWORD: keycloak
      KEYCLOAK_ADMIN: admin
      KEYCLOAK_ADMIN_PASSWORD: admin
    ports:
      - "8080:8080"
    depends_on:
      - keycloak-db

volumes:
  keycloak_data: {}
```

Backends should be configured with:
- `AUTH_ISSUER=http://localhost:8080/realms/assessment`
- `AUTH_JWKS_URL=http://localhost:8080/realms/assessment/protocol/openid-connect/certs`
- `AUTH_AUDIENCE=backend-api`

---

## Events and auditing

- Enable login and admin events in the realm settings.
- Consider an event listener SPI (e.g., to a message broker) to mirror identity changes into internal audit streams.
- Include `trace_id`, `tenant_id`, and `sub` in application logs; never log raw tokens.

---

## Security and operations

- TLS: Terminate TLS in front of Keycloak for any non-local environment.
- Backups: Use external Postgres with regular backups; avoid embedded dev DB for anything beyond local.
- Key rotation: Use Keycloak’s key rotation; invalidate old tokens appropriately.
- Upgrades: Pin container image versions; plan controlled upgrades with realm export/import as a fallback.
- Export realm config to version control (JSON) for reproducible environments.

---

## Migration and extensibility

- If migrating from app-native auth, phase-in Keycloak by:
  1) Standing up Keycloak and configuring clients/realm.
  2) Switching JWT validation to Keycloak while preserving user ids.
  3) Gradually moving user lifecycle into Keycloak.
- Extensibility: Use custom providers only when defaults do not suffice; prefer protocol mappers and Admin API first.

---

## See also

- `@architecture/middlewares.md`
- `@architecture/docker-and-compose-standards.md`
- `@permission/permissions.md`
- `@architecture/permission-service.md`


