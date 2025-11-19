# Traefik Gateway Configuration

This directory contains the Traefik gateway configuration for routing requests to backend services.

## Structure

- `traefik.yml` - Static configuration (entrypoints, logging, metrics, API settings)
- `dynamic/` - Dynamic configuration directory
  - `routers.yml` - Additional router configurations
  - `middlewares.yml` - Middleware definitions (compression, security headers, rate limiting)

## Configuration Overview

### Static Configuration (`traefik.yml`)

Defines:
- **Entrypoints**: HTTP (port 80) and HTTPS (port 443, commented for future use)
- **API & Dashboard**: Enabled on port 8080 (dev only, insecure)
- **Logging**: JSON format to stdout
- **Metrics**: Prometheus metrics endpoint at `/metrics`
- **Providers**: Docker provider for service discovery and file provider for dynamic config

### Dynamic Configuration

Most routing is handled via Docker labels in `docker-compose.yml`, but dynamic config files can be used for:
- Complex routing rules
- Shared middlewares
- Configuration that doesn't fit Docker labels

## Adding Routes for New Services

To add a new service route through Traefik, add labels to the service in `docker-compose.yml`:

```yaml
services:
  your-service:
    # ... other configuration ...
    labels:
      - "traefik.enable=true"
      - "traefik.http.routers.your-service.rule=PathPrefix(`/api/v1/your-service`)"
      - "traefik.http.routers.your-service.entrypoints=web"
      - "traefik.http.services.your-service.loadbalancer.server.port=${YOUR_SERVICE_PORT:-8084}"
    networks:
      - app_net
```

### Label Breakdown

- `traefik.enable=true` - Enable Traefik routing for this service
- `traefik.http.routers.{name}.rule` - Routing rule (typically `PathPrefix` for API routes)
- `traefik.http.routers.{name}.entrypoints` - Entrypoint to use (`web` for HTTP, `websecure` for HTTPS)
- `traefik.http.services.{name}.loadbalancer.server.port` - Backend service port

### Example: Adding a New Service

1. Add the service to `docker-compose.yml`:
```yaml
  new-service:
    build:
      context: ./services/new-service
    container_name: new-service
    restart: unless-stopped
    environment:
      - SERVICE_PORT=${NEW_SERVICE_PORT:-8084}
    labels:
      - "traefik.enable=true"
      - "traefik.http.routers.new-service.rule=PathPrefix(`/api/v1/new-service`)"
      - "traefik.http.routers.new-service.entrypoints=web"
      - "traefik.http.services.new-service.loadbalancer.server.port=${NEW_SERVICE_PORT:-8084}"
    networks:
      - app_net
```

2. Add the port to `env.example`:
```
NEW_SERVICE_PORT=8084
```

3. Restart the gateway (or it will auto-discover):
```bash
docker compose restart gateway
```

## Health Endpoints

Services should expose health endpoints at:
- `/health` - Liveness probe (process is alive)
- `/ready` - Readiness probe (dependencies are ready)

These endpoints are accessible through the service routes:
- `http://localhost/api/v1/assessment/health`
- `http://localhost/api/v1/assessment/ready`

## Middlewares

Common middlewares are defined in `dynamic/middlewares.yml`:

- **compress** - Gzip compression
- **security-headers** - Security headers (XSS protection, HSTS, etc.)
- **ratelimit** - Rate limiting (100 req/s average, 50 burst)

To use a middleware, add it to the router labels:
```yaml
labels:
  - "traefik.http.routers.your-service.middlewares=compress@file,security-headers@file"
```

## Observability

### Metrics

Traefik exposes Prometheus metrics at:
- Internal: `http://gateway:8080/metrics`
- External: `http://localhost:8080/metrics`

Prometheus is configured to scrape these metrics automatically.

### Dashboard

Traefik dashboard is available at:
- `http://localhost:8080/dashboard/`

**Note**: Dashboard is insecure in dev mode. In production, it should be:
- Disabled, or
- Protected with authentication, or
- Restricted by IP allowlist

### Logs

Traefik logs are output as JSON to stdout and collected by Promtail for Loki.

## Testing Routes

Test that routes are working:

```bash
# Test service route
curl http://localhost/api/v1/assessment/health

# Test Traefik dashboard
curl http://localhost:8080/dashboard/

# Test metrics endpoint
curl http://localhost:8080/metrics
```

## TLS (Future)

When TLS is needed, uncomment the `websecure` entrypoint in `traefik.yml` and configure certificate resolvers. Services can then use the `websecure` entrypoint:

```yaml
labels:
  - "traefik.http.routers.your-service.entrypoints=websecure"
```

## References

- [Traefik Documentation](https://doc.traefik.io/traefik/)
- `.cursor/rules/gateway-traefik-rule.mdc`
- `@architecture/gateway-traefik.md`

