# Architecture: API Gateway (Traefik)

This document describes how we use Traefik as the API gateway in local/dev environments (and as a baseline for prod). It terminates inbound HTTP(S), routes to backend services based on path rules, exposes metrics, and provides a place to add rate limiting and other middlewares.

---

## Goals

- Single entrypoint to all external routes (gateway).
- Path-based routing to services (`assessment`, `permission`, `auth`/Keycloak).
- Minimal config via Docker labels; service discovery from Compose.
- Expose Prometheus metrics; integrate with Grafana.
- Ready to add rate limits and other middlewares later.

Non-goals
- Full enterprise API management (use Kong/APISIX in future if needed).
- Complex mTLS or dynamic configuration backends (out of scope for initial phase).

---

## Traefik in Docker Compose (overview)

- Runs as a service `gateway` on the same Docker network as backend services.
- Discovers routes via Docker provider; configuration set with container labels.
- Only `gateway` is exposed to the host; internal services are private on the Docker network.
- Metrics: Traefik Prometheus endpoint enabled for scraping by Prometheus.

Key ports (example)
- 80: HTTP entrypoint (public)
- 8080: Traefik dashboard/metrics (optional; restrict in non-dev)

---

## Example labels (service routing)

For the `assessment` service:
```yaml
services:
  assessment:
    labels:
      - "traefik.enable=true"
      - "traefik.http.routers.assessment.rule=PathPrefix(`/api/v1/assessment`)"
      - "traefik.http.routers.assessment.entrypoints=web"
      - "traefik.http.services.assessment.loadbalancer.server.port=${SERVICE_PORT}"
      # Services keep the same prefix; no stripPrefix middleware
```

For the `permission` service:
```yaml
  permission:
    labels:
      - "traefik.enable=true"
      - "traefik.http.routers.permission.rule=PathPrefix(`/api/v1/permission`)"
      - "traefik.http.routers.permission.entrypoints=web"
      - "traefik.http.services.permission.loadbalancer.server.port=${SERVICE_PORT}"
      # Services keep the same prefix; no stripPrefix middleware
```

For Keycloak (auth endpoints passed through when needed):
```yaml
  keycloak:
    labels:
      - "traefik.enable=true"
      - "traefik.http.routers.auth.rule=PathPrefix(`/auth`)"
      - "traefik.http.routers.auth.entrypoints=web"
      - "traefik.http.services.auth.loadbalancer.server.port=8080"
```

Notes
- Prefer `PathPrefix` routing with a versioned, per-service prefix (`/api/v1/assessment`, `/api/v1/permission`).
- Services must keep (and serve) the same prefix; do not strip at the gateway.
- Keep non-external/internal services without labels (not exposed).

---

## Gateway service (Traefik) definition (compose snippet)

```yaml
gateway:
  image: traefik:v3.0
  command:
    - "--providers.docker=true"
    - "--providers.docker.exposedbydefault=false"
    - "--entrypoints.web.address=:80"
    # Metrics
    - "--metrics.prometheus=true"
    - "--metrics.prometheus.addrouterslabels=true"
    - "--api.dashboard=true"             # dev only; restrict/disable in prod
  ports:
    - "80:80"
    - "8080:8080"                        # dashboard/metrics, dev only
  volumes:
    - "/var/run/docker.sock:/var/run/docker.sock:ro"
  depends_on:
    - assessment
    - permission
    - keycloak
  networks:
    - appnet
```

Security notes
- Do not expose the dashboard (`:8080`) in shared/staging/prod without auth; disable or put behind basic auth/IP allowlists.
- Add TLS entrypoint (`websecure`) and certificates when moving beyond local/dev.

---

## Middlewares (rate limiting, headers) — future

Traefik supports middlewares that can be attached per-router:
- `rateLimit`: basic rate limiting (requests per interval).
- `headers`: security headers, HSTS, etc.
- `compress`: gzip compression.
- `cors`: configure CORS (allowed origins, methods, headers) for browser clients.

Example (rate limiting placeholder):
```yaml
  gateway:
    labels:
      - "traefik.http.middlewares.ratelimit.ratelimit.average=100"
      - "traefik.http.middlewares.ratelimit.ratelimit.burst=50"
      # Attach to router
      - "traefik.http.routers.assessment.middlewares=assessment-stripprefix@docker,ratelimit@docker"
```

---

## Observability

- Traefik exposes Prometheus metrics; Prometheus scrapes the gateway.
- For logs, we use Loki + Promtail (containers log to stdout; Promtail ships to Loki; Grafana reads from Loki).
- Each backend service should expose `/metrics` (Prom) and structured JSON logs to stdout.

---

## Security (TLS, CORS)

- TLS: add a `websecure` entrypoint with certificates when not in local/dev. Redirect `web` → `websecure`.
- CORS: configure a `cors` middleware at the gateway or inside services as needed for browsers.
- Dashboard: never expose Traefik dashboard publicly; disable or protect behind auth in non-dev.

---

## See also

- `@architecture/docker-and-compose-standards.md`
- `@architecture/project-structure.md`
- `@architecture/logging-telemetry.md`
- `@architecture/permission-service.md`


