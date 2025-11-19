# Phase 04 — Service Skeletons (Permission, Assessment)

## Goal
Create minimal Rust service skeletons for Permission and Assessment with health endpoints and containerization, routed via the gateway.

## Outcomes (What is achieved)
- Two services compile/run with a health route (e.g., `/health`).
- Dockerfiles exist and Compose starts these services.
- Gateway routes map to these services.

## Definition of Done
- `GET /health` returns 200 via direct container and via gateway.
- Services emit structured JSON logs.
- Build and run are documented (Makefile or scripts optional).

## Tasks (Checklist)
- [x] Initialize Rust services: `services/permission`, `services/assessment`.
- [x] Add health endpoints and minimal server bootstrap.
- [x] Add Dockerfiles and update Compose.
- [x] Add gateway routes to each service.
- [x] Document local run commands.

## Testing & Verification
- Health endpoints return OK through gateway.
- Logs visible in console and Loki.

## References
- `.cursor/rules/project-structure-rule.mdc`
- `.cursor/rules/logging-rules.mdc`
- `@architecture/project-structure.md`

## Time Estimate
~4 hours


---

## Status
- Completed: Both services (`permission`, `assessment`) return 200 on `GET /health` directly and via the Traefik gateway.

## Implementation notes (what changed)
- Service code
  - `services/permission/src/main.rs` and `services/assessment/src/main.rs` expose `GET /health`, initialize JSON logging via `tracing_subscriber`, and bind to `0.0.0.0` using `SERVICE_PORT` (defaults: permission=8082, assessment=8081).
  - Extra startup prints and a panic hook were added to `permission` to make silent exits visible during debugging.
- Dockerfiles
  - Both service Dockerfiles now:
    - Print the first lines of `src/main.rs` at build time (temporary debug) to verify the build context contains current sources.
    - Perform a final `cargo build --release` without cache mounts to avoid stale artifacts.
    - Set default runtime env `RUST_LOG=info` and `RUST_BACKTRACE=1` for better visibility.
    - Use a shell `CMD` wrapper that:
      - Echoes a “Starting …” line,
      - Runs the service binary,
      - Echoes the exit status,
      - Sleeps briefly to keep the container around if the process exits (temporary debug).
  - `permission/Dockerfile` now executes the binary explicitly (`/app/permission`) to avoid env-expansion pitfalls.
- Compose
  - `docker-compose.yml` wires both services with labels for Traefik and health checks:
    - `permission` → `/api/v1/permission` → container port `PERMISSION_PORT` (default 8082)
    - `assessment` → `/api/v1/assessment` → container port `ASSESSMENT_PORT` (default 8081)

## Why changes were needed
- The container initially exited immediately with exit code 0 and no logs due to a stale binary and a command that expanded to a directory (env not set), causing an immediate failure. Forcing a clean final build and running the explicit binary path fixed it and made failures observable.

## How to run (dev)
1) Build services (no cache to ensure fresh binaries the first time):
```
docker compose --progress=plain build permission --no-cache
docker compose --progress=plain build assessment --no-cache
```
2) Start services (or the whole stack):
```
docker compose up permission assessment
# or
docker compose up
```
3) Verify health:
- Direct container:
  - Permission: `curl http://localhost:8082/health`
  - Assessment: `curl http://localhost:8081/health`
- Via gateway:
  - Permission: `curl http://localhost/api/v1/permission/health`
  - Assessment: `curl http://localhost/api/v1/assessment/health`

## Production cleanup (when done debugging)
- In both service Dockerfiles:
  - Remove the build-time `sed` that prints `main.rs`.
  - Change `CMD` to exec form that runs the binary directly, e.g.:
    - `CMD ["/app/permission"]` or `CMD ["/app/assessment"]`
  - Optionally restore cache mounts around the final `cargo build` for faster rebuilds once layer invalidation is confirmed reliable.
- Reinstate `USER app` in runtime stages when debugging is complete.

