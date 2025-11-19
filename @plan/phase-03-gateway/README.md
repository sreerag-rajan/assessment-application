# Phase 03 — Gateway (Traefik)

## Goal
Introduce Traefik as the gateway with routing to service containers, TLS/local certs (if desired), and observability endpoints wired to Prometheus.

## Outcomes (What is achieved)
- Traefik container runs via Compose and routes to service backends.
- Static and dynamic configs stored in `gateway/traefik/`.
- Access logs and metrics enabled and discoverable.

## Definition of Done
- Gateway is reachable and forwards to health endpoints of services.
- Metrics (Traefik) scraped by Prometheus.
- Configuration aligns with `.cursor/rules/gateway-traefik-rule.mdc`.

## Tasks (Checklist)
- [x] Add Traefik service to Compose with proper entrypoints and providers.
- [x] Create static config (entrypoints, log, metrics).
- [x] Create dynamic config (routers, services, middlewares).
- [x] Expose dashboards securely (dev only).
- [x] Document how to add routes for new services.

## Testing & Verification
- `curl` to gateway routes returns healthy responses.
- Prometheus sees Traefik metrics.
- Access log lines visible in Loki.

**Note**: Health endpoint tests will return "Bad Gateway" until Phase 4 (Service Skeletons) is complete, as the services are currently placeholder containers without HTTP servers. This is expected behavior.

http://localhost:8080/dashboard/#/

## References
- `.cursor/rules/gateway-traefik-rule.mdc`
- `.cursor/rules/logging-rules.mdc`
- `.cursor/rules/middleware-rule.mdc`
- `@architecture/project-structure.md`

## Time Estimate
~4 hours


