## Architecture: Docker, Compose, and Containerization Standards

This document standardizes how all services in this repository are containerized and orchestrated locally with Docker Compose, while keeping a clear path to production and future Kubernetes deployment. It focuses on:

- Consistent Dockerfile patterns (multi-stage, cache-efficient)
- Standard health checks (liveness/readiness) and HTTP endpoints
- Environment-driven configuration (including ports)
- Compose structure and conventions for local development
- Operational hardening and K8S readiness

---

### Goals and non-goals

Goals
- Define a uniform Dockerfile template per service with fast, cache-friendly builds.
- Standardize health endpoints and container `HEALTHCHECK` behavior.
- Drive all network ports and configuration from environment files.
- Provide a single, composable `docker compose` setup for local dev.
- Ensure images follow best practices (small, non-root, labeled) and are K8S-ready.

Non-goals
- Choosing a single base image for all languages beyond examples. Rust is primary; patterns generalize to others.
- Full production infra (K8S manifests, ingress, etc.). This is a stepping stone.

---

## Repository layout for containers

To align with the existing workspace in `@architecture/project-structure.md`:

```
Backend/
  services/
    assessment/
      Dockerfile
      .dockerignore
      docker/
        entrypoint.sh
        healthcheck.sh
    permission/
      Dockerfile
      .dockerignore
      docker/
        entrypoint.sh
        healthcheck.sh
    user/
      Dockerfile
      .dockerignore
      docker/
        entrypoint.sh
        healthcheck.sh
  compose/
    docker-compose.yml
    docker-compose.dev.yml      # optional overrides for dev
    docker-compose.prod.yml     # optional overrides for prod-like runs
  env/
    .env                        # common defaults for local
    .env.dev                    # dev overrides
    .env.prod                   # prod-like overrides (no secrets)
```

Notes
- Keep one `Dockerfile` and `.dockerignore` per service under its directory.
- Place shared scripts under each service’s `docker/` to avoid cross-service coupling.
- Keep `compose/` files at repo root to orchestrate all services together.

---

## Standard environment variables

The following keys are reserved and should be honored by every service:

- SERVICE_NAME: logical service name (assessment|permission|user)
- SERVICE_PORT: internal container port the process binds to (e.g., 8080)
- SERVICE_HOST: 0.0.0.0 inside container (default)
- LOG_LEVEL, ENVIRONMENT, OTEL_*: see `@architecture/logging-telemetry.md`

All ports and connection strings must be parameterized via env. Do not hardcode ports in code or Dockerfiles; default using `ENV` and allow overrides via Compose `env_file`.

Fixed health standards (not env-driven; enforced across all services)
- Liveness path: `/health`
- Readiness path: `/ready`
- Docker HEALTHCHECK: `interval=10s`, `timeout=2s`, `start_period=10s`, `retries=3`

---

## Health endpoints (HTTP)

Each service must expose:

- Liveness: `GET /health`
- Readiness: `GET /ready`

Semantics
- /health returns 200 when the process is alive and the HTTP router is responsive.
- /ready returns 200 only when critical dependencies are ready (DB migrations applied and pool established; outbound clients warmed, etc.). Return 503 otherwise.
- Response body should be a small JSON object with at least `{ "status": "ok" }` and may include diagnostic fields in dev.

In Rust (Axum/Actix), add minimal handlers and wire them into the router; see service templates in `@architecture/rust-implementation.md`.

Why this naming?
- `/health` and `/ready` are concise and widely used; Kubernetes does not mandate specific paths.
- Historical `/healthz`/`/readyz` is common in Google/K8S components; both are acceptable. We standardize on `/health` and `/ready` for simplicity.

---

## Dockerfile standards (Rust example with cargo-chef)

Use multi-stage builds to cache dependencies and produce small, non-root runtime images. For Rust services, use `cargo-chef` to maximize layer caching.

Key rules
- Base: use official `rust:1-alpine` for builder; `alpine:3.20` for runtime.
- Separate “recipe” and “cook” steps via cargo-chef to cache dependencies.
- Build with `--release` and strip symbols when appropriate.
- Copy only the built binary and runtime assets to the final image.
- Set `USER` to a non-root uid/gid (e.g., 10001).
- Set `ENV` defaults only for `SERVICE_PORT`; health paths/probe timings are fixed and must not be parameterized.

Illustrative Dockerfile (Rust service)

```dockerfile
# syntax=docker/dockerfile:1.7

ARG RUST_VERSION=1.82
ARG APP_NAME=assessment

FROM rust:${RUST_VERSION}-alpine AS chef
RUN apk add --no-cache build-base pkgconfig openssl-dev clang ca-certificates curl
RUN cargo install cargo-chef --locked
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --bin ${APP_NAME}

FROM alpine:3.20 AS runtime
RUN addgroup -S app && adduser -S -G app -u 10001 app
WORKDIR /app

# Copy binary only
ARG APP_NAME=assessment
COPY --from=builder /app/target/release/${APP_NAME} /app/${APP_NAME}

# Minimal runtime deps
RUN apk add --no-cache ca-certificates curl

# Env-driven port (health paths/timings are fixed across services)
ENV SERVICE_NAME=${APP_NAME} \
    SERVICE_HOST=0.0.0.0 \
    SERVICE_PORT=8080

# Optional, purely informational for humans/tools (port is env-driven at runtime)
EXPOSE 8080

HEALTHCHECK --interval=10s --timeout=2s --start-period=10s --retries=3 \
  CMD curl -sf http://127.0.0.1:${SERVICE_PORT}/health || exit 1

USER 10001:10001

CMD ["/app/assessment"]
```

Notes
- We keep `EXPOSE 8080` as documentation only; effective mapping is controlled by Compose/K8S using `SERVICE_PORT`.
- For other languages, adopt a similar multi-stage pattern (Node: `npm ci` cached via `package-lock.json`; Go: `go mod download` then `go build`; Python: `pip install --no-cache-dir` with constraints).

---

## .dockerignore baseline

Each service should include a conservative `.dockerignore` to keep build contexts small:

```
target
node_modules
.git
.gitignore
.env*
Dockerfile*
docker-compose*.yml
**/*.log
**/.DS_Store
**/tmp
```

Adjust per language (e.g., exclude `venv` for Python).

---

## Entrypoint and healthcheck scripts

Standard scripts per service under `services/<svc>/docker/`:

- `entrypoint.sh`: sets sane defaults, prints startup info (service, version, port), and execs the service binary.
- `healthcheck.sh`: optional helper if HTTP health is not trivial; for HTTP services, prefer Dockerfile `HEALTHCHECK` as shown.

Ensure scripts are executable (`chmod +x`). Keep scripts POSIX-sh compatible.

---

## Compose structure and conventions

Compose files live in `compose/`:

- `docker-compose.yml`: base services and shared networks/volumes.
- `docker-compose.dev.yml`: dev-only overrides (bind mounts, extra ports, live reload).
- `docker-compose.prod.yml`: prod-like overrides for local testing (no bind mounts, mimics prod env).

Use `env_file` to load `.env` sets from `env/`:

```yaml
version: "3.9"

services:
  assessment:
    build:
      context: ../services/assessment
      dockerfile: Dockerfile
      args:
        - APP_NAME=assessment
    image: assessment:local
    env_file:
      - ../env/.env
      - ../env/.env.dev
    environment:
      - SERVICE_NAME=assessment
      - SERVICE_PORT=${ASSESSMENT_PORT}
    ports:
      - "${ASSESSMENT_PORT}:${ASSESSMENT_PORT}"
    healthcheck:
      test: ["CMD-SHELL", "curl -sf http://127.0.0.1:${SERVICE_PORT}/ready || exit 1"]
      interval: 10s
      timeout: 2s
      start_period: 10s
      retries: 3
    depends_on:
      db:
        condition: service_healthy
    networks: ["appnet"]

  db:
    image: postgres:16-alpine
    env_file:
      - ../env/.env
      - ../env/.env.dev
    environment:
      - POSTGRES_DB=${DB_NAME}
      - POSTGRES_USER=${DB_USER}
      - POSTGRES_PASSWORD=${DB_PASSWORD}
    ports:
      - "${DB_PORT}:${DB_PORT}"
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U ${DB_USER} -d ${DB_NAME} -h 127.0.0.1 -p ${DB_PORT}"]
      interval: 5s
      timeout: 3s
      retries: 10
    volumes:
      - pgdata:/var/lib/postgresql/data
    networks: ["appnet"]

networks:
  appnet: {}

volumes:
  pgdata: {}
```

---

## Gateway (Traefik) patterns

We use Traefik as the local/dev API gateway. It discovers services via Docker and routes based on path prefixes.

Gateway service:
```yaml
gateway:
  image: traefik:v3.0
  command:
    - "--providers.docker=true"
    - "--providers.docker.exposedbydefault=false"
    - "--entrypoints.web.address=:80"
    - "--metrics.prometheus=true"
    - "--metrics.prometheus.addrouterslabels=true"
    - "--api.dashboard=true"           # dev only
  ports:
    - "80:80"
    - "8080:8080"                      # dashboard/metrics, dev only
  volumes:
    - "/var/run/docker.sock:/var/run/docker.sock:ro"
  networks: ["appnet"]
```

Service routing via labels (example for `assessment`):
```yaml
assessment:
  labels:
    - "traefik.enable=true"
    - "traefik.http.routers.assessment.rule=PathPrefix(`/api/assessment`)"
    - "traefik.http.routers.assessment.entrypoints=web"
    - "traefik.http.services.assessment.loadbalancer.server.port=${SERVICE_PORT}"
    - "traefik.http.middlewares.assessment-stripprefix.stripPrefix.prefixes=/api/assessment"
    - "traefik.http.routers.assessment.middlewares=assessment-stripprefix@docker"
```

Recommendations
- Expose only `gateway` to the host; keep other services internal on `appnet`.
- Use one Docker network (`appnet`) for all internal communications.
- Add TLS and rate limiting middlewares when moving beyond local/dev.

---

## Observability stack (Compose snippets)

OpenTelemetry Collector (receives OTLP, exports to Tempo/Jaeger):
```yaml
otel-collector:
  image: otel/opentelemetry-collector:0.99.0
  command: ["--config=/etc/otel-collector-config.yml"]
  volumes:
    - ../infra/otel-collector/config.yml:/etc/otel-collector-config.yml:ro
  ports:
    - "4317:4317"   # OTLP gRPC
    - "4318:4318"   # OTLP HTTP
  networks: ["appnet"]
```

Tempo (traces backend; or use Jaeger):
```yaml
tempo:
  image: grafana/tempo:2.6.0
  volumes:
    - ../infra/tempo/config.yml:/etc/tempo.yml:ro
    - tempo-data:/var/tempo
  command: ["-config.file=/etc/tempo.yml"]
  networks: ["appnet"]
```

Prometheus + Alertmanager:
```yaml
prometheus:
  image: prom/prometheus:v2.55.0
  volumes:
    - ../infra/prometheus/prometheus.yml:/etc/prometheus/prometheus.yml:ro
  ports: ["9090:9090"]
  networks: ["appnet"]

alertmanager:
  image: prom/alertmanager:v0.27.0
  volumes:
    - ../infra/alertmanager/alertmanager.yml:/etc/alertmanager/alertmanager.yml:ro
  ports: ["9093:9093"]
  networks: ["appnet"]
```

Grafana:
```yaml
grafana:
  image: grafana/grafana:11.2.0
  ports: ["3000:3000"]
  volumes:
    - ../infra/grafana/provisioning:/etc/grafana/provisioning
  networks: ["appnet"]
```

Loki + Promtail (logs):
```yaml
loki:
  image: grafana/loki:3.1.0
  command: ["-config.file=/etc/loki/local-config.yml"]
  volumes:
    - ../infra/loki/local-config.yml:/etc/loki/local-config.yml:ro
  networks: ["appnet"]

promtail:
  image: grafana/promtail:3.1.0
  volumes:
    - /var/run/docker.sock:/var/run/docker.sock:ro
    - ../infra/promtail/config.yml:/etc/promtail/config.yml:ro
  command: ["-config.file=/etc/promtail/config.yml"]
  networks: ["appnet"]
```

RabbitMQ (with Prometheus metrics):
```yaml
rabbitmq:
  image: rabbitmq:3.13-management
  environment:
    - RABBITMQ_SERVER_ADDITIONAL_ERL_ARGS=-rabbit prometheus return_per_object_metrics true
  ports:
    - "5672:5672"
    - "15672:15672"    # management UI
  networks: ["appnet"]
```

Prometheus should scrape:
- gateway (Traefik metrics)
- services at `/metrics`
- otel-collector, rabbitmq (management exporter)
- tempo/loki (optional)

Conventions
- Always use `env_file` to supply ports and credentials. Do not inline secrets in Compose files.
- Use `depends_on` with `condition: service_healthy` so services wait for dependencies’ readiness.
- Map ports as `"${HOST_PORT}:${SERVICE_PORT}"` with both values coming from `env/` files.

---

## Environment files and port naming

Use clear, service-scoped variable names in `env/.env*`:

- ASSESSMENT_PORT=8081
- PERMISSION_PORT=8082
- USER_PORT=8083
- DB_PORT=5432

Containers consume `SERVICE_PORT` internally; Compose maps host→container ports using the above values. For example, set `SERVICE_PORT=${ASSESSMENT_PORT}` for the `assessment` service to ensure one source of truth.

---

## Build caching and performance

General
- Keep Docker contexts minimal with `.dockerignore`.
- Place dependency manifests (`Cargo.toml`, `package.json`, `requirements.txt`) as early as possible to maximize caching.
- Use BuildKit features (`# syntax=docker/dockerfile:1.7`) and `--mount=type=cache` to cache compiler and package manager artifacts.
- Avoid invalidating cache layers by minimizing changes in early COPY steps.

Rust specifics
- `cargo-chef` for dependency layer caching.
- Cache mounts for `/usr/local/cargo/registry` and `/app/target` during build.
- Consider `strip` or `-C strip=symbols` and `opt-level=z` for smaller binaries when acceptable.

---

## Image metadata and hardening

- OCI labels: add `org.opencontainers.image.title`, `description`, `version`, `revision` (git sha), `source`, `licenses`.
- Non-root: set `USER 10001:10001` in final images.
- Minimal base: prefer `-slim` or distroless for runtime images; install only necessary tools (e.g., `curl` for healthcheck).
- Read-only rootfs (optional): in K8S, set `readOnlyRootFilesystem: true`; mount a writable emptyDir for tmp if needed.
- Expose only what you need: rely on env-driven ports; `EXPOSE` is documentation only.

---

## Logging, telemetry, and stdout

All services should log to stdout in structured JSON as defined in `@architecture/logging-telemetry.md`. Do not write log files inside containers. Expose Prometheus metrics at `/metrics` when available (optional for dev; advisable for prod/K8S).

---

## Local workflows

Common commands (examples):

```bash
# Build all services
docker compose -f compose/docker-compose.yml build --parallel

# Start stack (dev)
docker compose -f compose/docker-compose.yml -f compose/docker-compose.dev.yml --env-file env/.env --env-file env/.env.dev up -d

# View logs
docker compose -f compose/docker-compose.yml logs -f assessment

# Rebuild a single service
docker compose -f compose/docker-compose.yml build assessment --no-cache
```

Keep the number of Compose files minimal; use explicit `--env-file` flags to make environment selection obvious.

---

## Kubernetes readiness (future)

The standards above make migration straightforward:

- Liveness/Readiness: map `/health` and `/ready` to `livenessProbe` and `readinessProbe`.
- Ports: use the same `SERVICE_PORT` environment and container port in Pod specs; Service objects expose cluster IPs without relying on Docker `EXPOSE`.
- Security: run as non-root; set PodSecurityContext and SecurityContext accordingly.
- Config: mount ConfigMaps/Secrets for environment variables; keep the same names where possible.
- Observability: continue emitting JSON logs to stdout; add OTLP exporter via env when available.

---

## Checklist (per service)

- Dockerfile follows multi-stage pattern with cache-friendly steps.
- `.dockerignore` present and minimal.
- Non-root user configured; minimal runtime base image.
- `HEALTHCHECK` defined hitting `/health` via `SERVICE_PORT`.
- `/health` and `/ready` implemented; `/metrics` optional.
- `SERVICE_PORT` accepted via env; no hardcoded ports in code.
- Compose service uses `env_file`, `depends_on: service_healthy`, and env-driven port mapping.
- Logs to stdout as structured JSON.
- Image carries OCI labels and has a small attack surface.

---

## Appendix: Example env/.env (dev-safe, no secrets)

```
ENVIRONMENT=dev
LOG_LEVEL=info

ASSESSMENT_PORT=8081
PERMISSION_PORT=8082
USER_PORT=8083

DB_NAME=appdb
DB_USER=app
DB_PASSWORD=app_pw
DB_PORT=5432
```

These values are for local development only. Production configuration must be supplied via a secure secret store or environment injection in the target platform.


