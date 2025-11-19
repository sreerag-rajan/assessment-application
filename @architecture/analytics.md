# Architecture: Analytics - Plan (Now vs Later)

This document outlines what to set up now to keep analytics-ready, and what to add later when you need dashboards and KPIs. No analytics datastore is provisioned yet; we only add minimal instrumentation and standards so adding an OLAP/TS database later requires no major changes.

---

## Goals

- Make services analytics-ready without standing up heavy infra now.
- Ensure domain events and telemetry include tenant/user context for future aggregation.
- Keep the path open to add an OLAP/time-series backend and dashboards later.

Non-goals
- Building a full analytics pipeline or data warehouse now.
- Finalizing schemas for analytics tables (defined when we add the store).

---

## Do now (low-effort, high leverage)

- Domain events (Outbox)
  - Emit integration domain events for key actions (e.g., assessment.started/completed, submission.*).
  - Include `tenant_id`, `user_id` (where relevant), `trace_id`, `occurred_at`, and a stable `schema_version`.
  - Keep payloads stable and version when breaking changes are needed.

- Prometheus metrics (business counters/timers)
  - Add a small set of business metrics per service (e.g., assessments_created_total, submissions_completed_total, handler_duration_ms).
  - Expose at `/metrics`; keep labels low-cardinality (tenant_id should not be a label).

- Logs and traces
  - Include `trace_id`, `tenant_id`, `user_id` in logs (fields, not labels).
  - Use OpenTelemetry spans for critical flows to enable future correlative analysis.

---

## Add later (when you need dashboards/KPIs)

- Storage
  - OLAP/TS database: ClickHouse (recommended) or TimescaleDB; alternatives: Druid/Pinot.
  - Optional search store: OpenSearch/Elasticsearch if you need flexible payload search.

- Ingestion
  - Analytics consumer service that subscribes to Outbox/broker events and writes to OLAP tables (partitioned by time and tenant).
  - Optional CDC (Debezium) or batch ETL for derived aggregates.

- Modeling
  - Raw append-only event tables with stable schemas.
  - Materialized views for funnels, cohorts, retention, and daily/weekly rollups.

- Visualization and BI
  - Grafana dashboards (ClickHouse datasource) for KPIs alongside ops dashboards.
  - Optional BI: Superset or Metabase for ad-hoc analytics.

- Governance
  - PII handling policy (masking/encryption), retention policies (TTL), and access controls.

---

## Impact on current architecture

- No gateway or middleware changes required.
- Leverage existing Outbox/events and OpenTelemetry/logging standards.
- When ready, add the analytics consumer and OLAP stack in Compose; services remain unchanged aside from adding new events/fields over time.

---

## See also

- `@architecture/events-and-messaging.md`
- `@architecture/logging-telemetry.md`

