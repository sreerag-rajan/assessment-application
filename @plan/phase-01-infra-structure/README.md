# Phase 01 — Infra & Project Structure

## Goal
Establish the repository structure and minimal Dockerized scaffolding so that `docker compose up` brings up containers for core services (even as no-op servers) without internal business logic.

## Outcomes (What is achieved)
- Consistent project layout per `@architecture/project-structure.md`.
- Service directories created (permission, assessment, auth, gateway config).
- Base Dockerfiles for services; a working `docker-compose.yml` skeleton.
- Shared network and common environment wiring in Compose.

## Definition of Done
- `docker compose up` starts all containers successfully.
- Services expose health endpoints (or no-op commands) and remain healthy.
- Project layout aligns with four-layer structure and naming conventions.
- No secrets in repo; sample env files provided.

## Tasks (Checklist)
- [x] Create base repo structure per `@architecture/project-structure.md`.
- [x] Add service folders: `services/permission`, `services/assessment`, `services/auth`.
- [x] Add gateway folder/config: `gateway/traefik/` (static/dynamic config).
- [x] Author minimal Dockerfiles for each service (hello-world/no-op).
- [x] Create root `docker-compose.yml` with networks and volumes.
- [x] Add `.env.example` for shared variables. (See notes: created `env.example` due to dotfile restriction)
- [ ] Document make/tasks for local spins (optional).

## Testing & Verification
- Run `docker compose up` and verify all containers are healthy.
- Check container logs; in Phase 01 expect minimal/no logs; confirm absence of errors.
- Confirm container restart policy and graceful shutdown.

## References
- `.cursor/rules/project-structure-rule.mdc`
- `.cursor/rules/docker-compose-rule.mdc`
- `.cursor/rules/logging-rules.mdc`
- `.cursor/rules/middleware-rule.mdc`
- `@architecture/project-structure.md`

## Time Estimate
~6 hours


## Implementation notes & logs
- Created `docker-compose.yml` with three services (`permission`, `assessment`, `auth`) and a shared network `app_net` (`${APP_NETWORK:-assessment_app_net}`).
- Added minimal Dockerfiles in `services/*` using `alpine:3.20` with a no-op long-running command (`sleep infinity`) to keep containers healthy in Phase 01 (no app logic yet).
- Stubbed `gateway/traefik/` for future gateway work (Phase 03).
- Environment: Could not commit a root `.env.example` due to environment restrictions on dotfiles. Added `env.example` at repo root instead; copy it to `.env` locally if desired.
- Healthchecks: Compose healthchecks use a simple `echo healthy` to mark containers as healthy; replace with real health endpoints in Phase 04+.

Observations from local run:
  - All three containers (`permission`, `assessment`, `auth`) are healthy with no restarts observed.
  - Logs are empty/minimal as expected for no-op images in Phase 01.

Commands to run locally:

```bash
docker compose up -d --build
docker compose ps
# Expect: permission | assessment | auth -> State: running (healthy)
```

Debug notes:
- If containers do not become healthy, confirm Docker Desktop is running and Compose v2 is available (`docker compose version`).
- On Windows, if `sleep infinity` is problematic, switch to `tail -f /dev/null` in the Dockerfiles.
- Ensure the network name is not colliding; adjust `APP_NETWORK` in `env.example` or `.env`.

