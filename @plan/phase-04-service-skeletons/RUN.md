# Running Services Locally

## Prerequisites

- Docker and Docker Compose installed
- Rust toolchain (optional, for local development without Docker)

## Running with Docker Compose

### Start all services

```bash
docker-compose up --build
```

This will:
- Build the Rust services (permission and assessment)
- Start all services including the gateway, observability stack, etc.
- Services will be available through the gateway at:
  - `http://localhost/api/v1/permission/health`
  - `http://localhost/api/v1/assessment/health`

### Start only the service containers

```bash
docker-compose up --build permission assessment gateway
```

### Check service health directly

```bash
# Permission service (direct)
curl http://localhost:8082/health

# Assessment service (direct)
curl http://localhost:8081/health

# Via gateway
curl http://localhost/api/v1/permission/health
curl http://localhost/api/v1/assessment/health
```

### View logs

```bash
# All services
docker-compose logs -f

# Specific service
docker-compose logs -f permission
docker-compose logs -f assessment
```

Logs are emitted as structured JSON and can be viewed in:
- Console (docker-compose logs)
- Loki (http://localhost:3100)
- Grafana (http://localhost:3000, default credentials: admin/admin)

## Running Locally (without Docker)

### Build services

```bash
# From workspace root
cargo build --release
```

### Run permission service

```bash
cd services/permission
SERVICE_NAME=permission SERVICE_PORT=8082 ENVIRONMENT=dev RUST_LOG=info cargo run --release
```

### Run assessment service

```bash
cd services/assessment
SERVICE_NAME=assessment SERVICE_PORT=8081 ENVIRONMENT=dev RUST_LOG=info cargo run --release
```

### Test health endpoints

```bash
curl http://localhost:8082/health  # permission
curl http://localhost:8081/health  # assessment
```

## Environment Variables

- `SERVICE_NAME`: Service identifier (defaults to service name)
- `SERVICE_PORT`: Port to bind to (defaults: permission=8082, assessment=8081)
- `ENVIRONMENT`: Environment name (dev/staging/prod, defaults to "dev")
- `RUST_LOG`: Log level filter (defaults to "info")

## Verification Checklist

- [ ] Services start without errors
- [ ] Health endpoints return 200 OK
- [ ] Structured JSON logs are emitted
- [ ] Gateway routes work correctly
- [ ] Logs visible in Loki/Grafana

