# Architecture: Logging and Telemetry

This document defines structured logging for all services with console JSON output, clear categories (system, api, event), and context propagation so logs are searchable and correlated across requests and services. It is Loki/Grafana friendly and Prometheus-adjacent, but initially writes only to stdout. Metrics are exposed via Prometheus for services and the gateway (Traefik); logs can be shipped with Promtail to Loki and viewed in Grafana. Traces are captured via OpenTelemetry and exported through an OTel Collector to Tempo/Jaeger.

---

## Goals and non-goals

Goals
- Emit structured JSON logs to stdout with consistent fields across services.
- Include file, line, module, and function when available; enrich via spans.
- Categorize logs as `system`, `api`, or `event` for easy filtering.
- Propagate trace, tenant, and user context; correlate across services.
- Keep cardinality healthy for Loki labels; defer persistence to log backends later.

Non-goals
- File-based logging. We only use stdout/stderr.

---

## Log levels

- Rust standard levels: `trace`, `debug`, `info`, `warn`, `error`. There is no native `fatal` level.
- If a fatal condition occurs, log an `error` with `severity_text="FATAL"` and terminate the process (gracefully).

---

## Output format and destination

- Destination: stdout (console). No files.
- Format: JSON (one line per event). Example fields below.
- Framework: use `tracing` + `tracing-subscriber` JSON formatter (or equivalent) with options to include file, line, module, and span fields.

---

## Common fields (schema guidance)

Each log entry should include:
- timestamp: RFC3339/UTC
- level: trace|debug|info|warn|error
- service: e.g., assessment|permission|user
- environment: dev|staging|prod
- category: system|api|event
- trace_id: from RequestContext or generated at ingress
- tenant_id?: string
- user_id?: string
- tags?: string[] (low-count, curated keywords)
- file?: string, line?: number, module?: string, function?: string
- span: optional span_name/span_id if available
- message: string (human-readable)
- data: object (free-form contextual fields, safe for search/diagnosis)

Category-specific additions:
- API
  - http: { method, path, route?, status, duration_ms, bytes_in?, bytes_out? }
- Event
  - event: { name, id, direction: "published"|"consumed" }
- System
  - system: { action: "startup"|"shutdown"|"db_connected"|... }

Keep sensitive values out of logs (passwords, tokens, secrets). Never log raw JWTs; use user_id and stable identifiers only.

---

## Categories and origin

- category
  - system: lifecycle and platform logs (startup, config loaded, DB connected, dispatcher started).
  - api: logs produced while handling an HTTP/gRPC request.
  - event: logs produced while publishing or consuming an event.
- origin (in context)
  - origin.kind: "api" | "event" | "system"
  - For event origin, include event_id, event_name, direction.
  - For api origin, include request data via http.* fields.

The RequestContext should carry `trace_id`, `tenant_id?`, `user_id?`, and `origin`. See `@architecture/context-propagation.md`.

---

## Spans and enrichment

- Start a span at API ingress (controller) and include: category="api", trace_id, tenant_id?, user_id?, http.method, http.path.
- Start a span at event consumption start and include: category="event", trace_id, event.name, event.id, direction="consumed".
- Within functions, either:
  - add child spans via `#[instrument]` (captures function name and selected fields), or
  - attach fields to existing spans so file/line/module are auto-captured by the formatter.

This ensures shared code (used by both API and events) inherits the correct context without manually passing category flags everywhere.

---

## Usage guidance

System logs (category=system)
- On startup: service name, version, environment, build info.
- On config load: which features are enabled (no secrets).
- On external connections: DB connected, queue/broker connected (later), outbox dispatcher started.
- On shutdown: graceful termination details.

API logs (category=api)
- Entry: level=info, method, path, route?, trace_id.
- Exit: level=info, status, duration_ms; level=warn for slow requests; level=error with error.kind and stack (if available).
- Steps: at key decisions or failures; use `debug` for noisy details in dev.

Event logs (category=event)
- Publish attempt: level=info, event.name, event.id, direction=published, trace_id.
- Publish result: mark success or include error and backoff schedule.
- Consume start: level=info, event.name, event.id, direction=consumed.
- Handler result: completed or failed, attempts, next_attempt_at (if retrying).
- Debug (when enabled): payload snapshots (redacted), headers/metadata, idempotent-duplicate skips, backoff calculations, and internal handler steps.
- Warn: slow handlers and repeated retries nearing DLQ thresholds.
- Error: handler failures, publish/consume errors (include stable error.kind and retry policy hints).

---

## Tags (search helpers)

- Optional `tags: string[]` allows fast filtering (e.g., ["db","migration"], ["cache","miss"], ["permission","deny"]).
- Keep short, stable vocabularies; avoid unique values in tags (high cardinality).

---

## Configuration

Environment variables (suggested):
- SERVICE_NAME=assessment|permission|user
- ENVIRONMENT=dev|staging|prod
- RUST_LOG=info,app=debug (or per-module overrides)
- LOG_FORMAT=json (future: allow text for local dev if desired)
- REQUEST_TRACE_HEADER=x-request-trace (align with middleware)

Runtime behavior:
- Include file/line/module via formatter settings.
- Include function via `#[instrument]` spans or explicit field.
- Sampling: enable at `debug` in dev; in prod default to `info` and raise temporarily when diagnosing.

---

## Loki/Grafana considerations

- Write JSON to stdout; let the collector (e.g., promtail) forward to Loki.
- Keep labels low-cardinality: service, environment, level, category.
- Keep high-cardinality values (trace_id, tenant_id, user_id, tags) as fields only.
- Example Loki labels: {service, environment, category, level}

---

## Metrics (Prometheus) and alerting

- Each service exposes `/metrics` in Prometheus format; Traefik also exposes metrics.
- Standardize on:
  - RED metrics (HTTP): request rate, error rate, duration (histograms).
  - USE metrics (resources): utilization, saturation, errors (e.g., DB pool, thread pool).
- Labels: {service, route?, method, status?} — keep cardinality controlled.
- SLOs: define targets per service (e.g., 99% < 300ms for p95 on key routes); dashboards in Grafana.
- Alerting: Use Alertmanager rules for availability, latency, error rate, and dependency health.

---

## Tracing (OpenTelemetry)

- Instrument services with OpenTelemetry SDK for traces and spans.
- Export via OTLP to an OpenTelemetry Collector (in Compose) and then to Tempo/Jaeger.
- Propagate context across services using standard W3C TraceContext headers.
- Correlate logs with traces by embedding `trace_id` in log fields; many formatters add it from the active span.
- Sampling: head sampling in dev at higher rates; reduce in prod. Consider tail sampling at the Collector if needed.

---

## Examples (illustrative JSON)

API (successful request)
```json
{
  "timestamp": "2025-11-13T08:35:10.123Z",
  "level": "info",
  "service": "assessment",
  "environment": "dev",
  "category": "api",
  "trace_id": "req-abc-123",
  "tenant_id": "t_123",
  "user_id": "u_456",
  "file": "controller/http/assessments.rs",
  "line": 74,
  "module": "controller::http::assessments",
  "function": "get_assessment",
  "http": { "method": "GET", "path": "/v1/assessments/av_01", "status": 200, "duration_ms": 23 },
  "message": "request completed"
}
```

Event (consumed, success)
```json
{
  "timestamp": "2025-11-13T08:36:01.555Z",
  "level": "info",
  "service": "assessment",
  "environment": "dev",
  "category": "event",
  "trace_id": "req-xyz-999",
  "event": { "name": "evaluation.start", "id": "evt-42", "direction": "consumed" },
  "function": "evaluation_consumer",
  "message": "event handled successfully"
}
```

System (startup)
```json
{
  "timestamp": "2025-11-13T08:30:00.000Z",
  "level": "info",
  "service": "assessment",
  "environment": "dev",
  "category": "system",
  "system": { "action": "startup" },
  "message": "service starting",
  "data": { "version": "0.1.0", "features": ["multi_tenant","events_outbox"] }
}
```

Fatal-equivalent (process exit)
```json
{
  "timestamp": "2025-11-13T08:40:00.000Z",
  "level": "error",
  "severity_text": "FATAL",
  "service": "assessment",
  "environment": "prod",
  "category": "system",
  "message": "failed to bind port 8080 after retries; exiting"
}
```

---

## Security and privacy

- Never log secrets (tokens, passwords, private keys). Mask or omit sensitive values.
- Use stable identifiers (user_id, tenant_id) rather than personal data.
- Consider PII policies; scrub or hash only when absolutely necessary for diagnosis.

---

## Summary

- JSON logs to stdout using tracing, with consistent fields and categories.
- Context comes from `RequestContext` and spans, so shared code logs correctly whether invoked by API or events.
- Low-cardinality labels enable good Loki performance later; everything else remains searchable as fields.

---

## See also

- `@architecture/analytics.md`


