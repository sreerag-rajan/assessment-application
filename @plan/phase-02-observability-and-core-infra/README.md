# Phase 02 — Observability & Core Infra

## Goal
Add Prometheus, Grafana, Loki, RabbitMQ, and Keycloak to `docker-compose`, wired into networks and volumes, ready for integration by app services.

## Outcomes (What is achieved)
- Prometheus scrapes targets; Grafana dashboards accessible.
- Loki stack available; logs from services routed to Loki.
- RabbitMQ running with management UI; dev vhost/users created.
- Keycloak running with initial realm/clients/users (dev).

## Definition of Done
- `docker compose up` brings up infra containers healthy.
- Access to Grafana, Loki, RabbitMQ UI, Keycloak admin is verified.
- Base configs and volumes are persisted for local dev.
- No sensitive secrets committed; sample env files provided.

## Tasks (Checklist)
- [x] Add services to `docker-compose.yml` with ports, volumes, and networks.
- [x] Provide Prometheus config for scraping app/gateway metrics. (Initial: self-scrape; extend in Phase 03 for Traefik)
- [x] Provision Grafana with base datasources (Prometheus, Loki).
- [x] Configure Loki and Promtail (docker discovery) for logs.
- [x] Configure RabbitMQ dev vhost and user (defaults via env).
- [x] Provision Keycloak realm via import (dev realm).
- [x] Document local URLs and credentials in `README`.

## Testing & Verification
- UIs reachable: Grafana, RabbitMQ mgmt, Keycloak admin.
- Prometheus targets show up and scrape successfully.
- Loki receives logs; basic query returns entries.
- Security sanity: defaults are dev-only, secrets excluded from repo.

## References
- `.cursor/rules/logging-rules.mdc`
- `.cursor/rules/events-rule.mdc`
- `.cursor/rules/keycloak-rule.mdc`
- `.cursor/rules/docker-compose-rule.mdc`
- `@architecture/project-structure.md`

## Time Estimate
~10 hours


## Implementation notes & logs
- Added infra services to Compose: `prometheus`, `grafana`, `loki`, `promtail`, `rabbitmq`, `keycloak`, all on `app_net`.
- Prometheus: mounted `infra/prometheus/prometheus.yml` (self-scrape for now; will add Traefik/app targets in Phases 03–04).
- Grafana: provisioned datasources (`infra/grafana/provisioning/datasources/datasources.yml`) for Prometheus and Loki; admin creds from env.
- Loki: file-system storage with `loki-data` volume; config at `infra/loki/config.yml`.
- Promtail: docker service discovery via Docker socket; scrapes container logs and pushes to Loki. On Windows, Docker Desktop + WSL2 is required for `/var/run/docker.sock` and `/var/lib/docker/containers` mounts to function inside the Linux VM.
- RabbitMQ: management UI exposed; defaults via env vars; persisted data volume.
- Keycloak: dev realm imported from `infra/keycloak/realm-export.json`; admin user from env; run with `start-dev`.
- Loki config fix (WAL/compactor): configured `ingester.wal.dir: /loki/wal` and `compactor.working_directory: /loki/compactor` to ensure writes land in the mounted `loki-data` volume and avoid permission errors (`mkdir wal: permission denied`).

Local URLs (dev defaults):
- Prometheus: `http://localhost:9090`
- Grafana: `http://localhost:3000` (user `${GF_SECURITY_ADMIN_USER:-admin}`, pass `${GF_SECURITY_ADMIN_PASSWORD:-admin}`)
- Loki API: `http://localhost:3100`
- RabbitMQ UI: `http://localhost:15672` (user `${RABBITMQ_DEFAULT_USER:-guest}`, pass `${RABBITMQ_DEFAULT_PASS:-guest}`)
- Keycloak Admin: `http://localhost:8080` (user `${KEYCLOAK_ADMIN:-admin}`, pass `${KEYCLOAK_ADMIN_PASSWORD:-admin}`)

Run & verify:

```bash
docker compose up -d --build
docker compose ps
# Expect infra containers running (healthy where applicable)

# Prometheus targets:
open http://localhost:9090/targets

# Grafana login:
open http://localhost:3000

# RabbitMQ management:
open http://localhost:15672

# Keycloak admin:
open http://localhost:8080
```

Loki log check (via Grafana Explore):
- Explore → Data source: Loki → Query: `{service!="promtail"} |= "permission"` (or another container name) to see container stdout entries.

Debug notes:
- Windows: if promtail cannot access Docker logs, ensure Docker Desktop is running with WSL2 backend and file sharing permits `/var/run/docker.sock` and `/var/lib/docker/containers` into containers.
- If Grafana cannot see datasources, confirm provisioning folder mapping and container logs for provisioning.
- If Keycloak import fails, check container logs; ensure `infra/keycloak/realm-export.json` maps to `/opt/keycloak/data/import/dev-realm.json` and `--import-realm` is set.
 - If Loki fails with WAL/compactor errors, ensure the updated `infra/loki/config.yml` is in place, then restart only Loki and Promtail:
```bash
docker compose up -d --no-deps --build loki promtail
docker logs -f loki
```

