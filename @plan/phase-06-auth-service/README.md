# Phase 06 — Auth Service + Keycloak

## Goal
Implement authentication flows using Keycloak: create users, login, token validation and JWKS offline verification for services.

## Outcomes (What is achieved)
- Auth service endpoints for signup/login (dev scope) operational.
- Keycloak realm/clients integrated; JWT validation utilities.
- Docs for local user creation and login flows.

## Definition of Done
- Able to create a user and login to obtain a JWT.
- Services validate JWT offline using JWKS.
- No per-request calls to Keycloak for authorization decisions.

## Tasks (Checklist)
- [ ] Configure Keycloak realm/clients and client secrets (dev).
- [ ] Implement signup/login flow (or docs for admin-created users).
- [ ] Implement JWT validation helper crate for services.
- [ ] Provide Postman/HTTPie examples.

## Testing & Verification
- Create user, login, verify token claims.
- Validate JWT in service health/protected test route.

## References
- `.cursor/rules/keycloak-rule.mdc`
- `.cursor/rules/permission-service-rule.mdc`
- `.cursor/rules/middleware-rule.mdc`

## Time Estimate
~8 hours


