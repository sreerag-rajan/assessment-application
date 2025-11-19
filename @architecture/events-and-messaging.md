# Architecture: Events and Messaging

This application is event-driven. Events are emitted to signal facts that happened (e.g., `assessment.completed`) and command-like directives to do work (e.g., `evaluation.start`). Both forms are supported. The design separates the event abstraction from the transport (queue/broker) so the system can run without a broker initially and adopt one later with minimal code change.

---

## Goals and non-goals

Goals
- Separate event concepts from transport (broker-agnostic core).
- Provide reliable publishing and consuming with accountability and recoverability using Outbox (published events) and Inbox (consumed events) tables.
- Support in-process subscribers for simple/local workflows, and broker-backed messaging for cross-service communication.
- Preserve traceability (trace id), tenancy, and user context across event flows.

Non-goals
- Choosing a specific broker (Kafka/RabbitMQ/NATS). Adapters can be added later.
- Exactly-once delivery at transport level. We target at-least-once with idempotent consumers.

---

## Event taxonomy

- Domain Events (fact): immutable statements about something that happened. Example: `assessment.completed`.
- Integration Events (fact for other services): serializable representation of a domain event meant for other services.
- Commands (directive): request to perform work. Example: `evaluation.start`. These are also messages but semantically requests.

Event naming
- Use dot-separated names: `<bounded_context>.<noun>.<verbPast|verb>`
  - Facts: `assessment.completed`, `attempt.scored`
  - Commands: `evaluation.start`, `grading.recompute`
- Version with a numeric suffix if the payload changes in a breaking way: `assessment.completed.v2`.

---

## Core design: decouple app from broker

- In-process Event Bus (local): publish/subscribe within a single service process. Useful for orchestration that doesn’t need durability between services.
- Outbox/Inbox (DB-backed reliability):
  - Outbox (Published Events): record-to-broker publishing with durable tracking.
  - Inbox (Consumed Events): idempotent, durable consumption with status tracking.
- Broker Adapter (optional): translates Outbox entries to a specific broker and Inbox from broker to handlers.

This allows:
1) Run without a broker: emit domain events; local subscribers run in the same process. Optionally still persist Outbox for auditing.
2) Add a broker later: enable the adapter to publish Outbox entries to the broker and consume into Inbox.

---

## Context propagation

Include standard metadata with every message:
- `event_id` (UUID), `name`, `occurred_at`
- `trace_id` (from RequestContext), `correlation_id` (chain), `causation_id` (parent event id)
- `tenant_id?`, `user_id?` (if relevant)
- `schema_version`

See `@architecture/context-propagation.md` for how `trace_id`, tenant, and auth propagate.

---

## Database: Outbox (Published Events) and Inbox (Consumed Events)

Per-service ownership and naming
- Each service owns and manages its own event tables (microservice principle). Use service-specific table names.
- Naming convention examples:
  - `assessment_outbox_events`, `assessment_inbox_events`
  - `permission_outbox_events`, `permission_inbox_events`
  - `user_outbox_events`, `user_inbox_events`

Statuses
- Outbox: `PENDING` → `PUBLISHED` | `FAILED` (optionally `RETRYING`, `DEAD_LETTER`)
- Inbox: `IN_PROGRESS` → `COMPLETED` | `FAILED` (optionally `RETRYING`, `DEAD_LETTER`)

Schema note
- Detailed column definitions and indexes will be specified in the database schema documentation. This document focuses on behavior and flow.

Retention
- Keep `PUBLISHED`/`COMPLETED` for a bounded time (e.g., 7–30 days). Archive or compact regularly.

---

## Publish flow (Outbox pattern)

1) Domain code completes its write(s) and records an Outbox row in the same DB transaction as the state change (if possible).
2) An async dispatcher scans the service's Outbox for items that are due (pending or retry-eligible).
3) For each row:
   - Serialize payload (already there), send via Broker Adapter (or no-op/in-process if no broker).
   - On success: set `status='PUBLISHED'`, `published_at=now()`.
   - On failure: increment `attempts`, set `status='FAILED'` or `RETRYING` with `next_attempt_at=now()+backoff(attempts)`.
4) Dead-letter after max attempts; expose metrics and alarms.

Notes
- If running without a broker, you may still mark as `PUBLISHED` after dispatching to local subscribers (document this operational mode).

---

## Consume flow (Inbox pattern)

1) Broker Adapter receives a message (or local publisher hands one off). Start an ingest transaction:
   - Record an Inbox entry with `status='IN_PROGRESS'`. Enforce a uniqueness constraint like `(event_id, consumer_name)` for idempotency.
   - If duplicate, decide whether to re-run (idempotent handler) or skip.
2) Invoke the handler (Application/Service layer). Handlers must be idempotent.
3) On success: set `status='COMPLETED'`, `completed_at=now()`.
4) On failure: increment `attempts`, set `status='FAILED'` or `RETRYING` with `next_attempt_at=now()+backoff`.
5) Dead-letter after max attempts.

---

## In-process vs broker-backed

- In-process (no broker):
  - Pros: simplest, lowest latency, no external infra.
  - Cons: no durability across process crashes; no cross-service decoupling.
  - Use for strictly local workflows inside one service.

- Broker-backed:
  - Pros: durable, backpressure, scaling, decoupling across services.
  - Cons: infra complexity, need retry/poison handling.
  - Use for cross-service communication and for workloads that can spike.

Recommendation
- Keep the abstraction separate: domain publishes to local bus; an Integration Publisher subscribes to selected domain events and writes them to Outbox (integration events). This decouples domain code from transport choice.

---

## Handlers and layering

- Domain emits events from Service layer.
- Integration Publisher (Application Service or dedicated module) maps domain → integration events, writes Outbox.
- Consumers live in Application/Service layer and call underlying services/repositories.
- Repositories never publish or consume events directly.

---

## Idempotency, ordering, and retries

- Idempotency: enforce via `(event_id, consumer_name)` in Inbox and ensure handlers are safe on retry.
- Ordering: do not rely on global ordering. Partition by aggregate id if strict ordering is required (broker feature). Within a partition, process sequentially.
- Retries: exponential backoff, jitter, max attempts, and DLQ. Consider per-event-type policies.

---

## Message shape (illustrative)

```json
{
  "event_id": "2a9f...",
  "name": "assessment.completed",
  "schema_version": 1,
  "occurred_at": "2025-11-13T08:22:10Z",
  "trace_id": "req-abc-123",
  "correlation_id": "flow-xyz",
  "causation_id": "prev-evt",
  "tenant_id": "t_123",
  "user_id": "u_456",
  "payload": {
    "assessment_version_id": "av_01",
    "attempt_id": "att_42",
    "score": 78.5
  }
}
```

---

## Minimal Rust traits (conceptual)

```rust
#[async_trait::async_trait]
pub trait EventBus {
    async fn publish_local(&self, evt: IntegrationEvent) -> anyhow::Result<()>; // in-process subscribers
    async fn publish_outbox(&self, ctx: &RequestContext, evt: IntegrationEvent) -> anyhow::Result<()>; // persists to outbox
}

#[async_trait::async_trait]
pub trait BrokerAdapter {
    async fn send(&self, evt: IntegrationEvent) -> anyhow::Result<()>;          // outbox -> broker
    async fn start_consume(&self, consumer: Box<dyn EventConsumer>) -> anyhow::Result<()>; // broker -> inbox
}

#[async_trait::async_trait]
pub trait EventConsumer: Send + Sync {
    fn name(&self) -> &'static str; // consumer_name
    async fn handle(&self, ctx: &RequestContext, evt: IntegrationEvent) -> anyhow::Result<()>;
}
```

These traits allow a no-broker mode (loopback to `publish_local`) and a broker-backed mode (outbox dispatcher + adapter).

---

## Ops and observability

- Metrics: outbox pending/failed, inbox failed, oldest pending age, publish latency, consumer lag.
- Dashboards: per event type success/failure rates.
- Alarms: DLQ entries, large backlog, repeated failures (Alertmanager).
- Admin tools: requeue outbox/inbox, move to DLQ, replay filters by event type/time window.
- RabbitMQ: enable prometheus plugin; scrape broker metrics; surface DLQ queues and consumer lags in Grafana.

---

## Recommended approach for this project

1) Implement the abstraction (EventBus + Outbox/Inbox) with in-process subscribers first.
2) Persist Outbox for important integration events even before a broker; you get auditability and can replay.
3) Add a Broker Adapter (Kafka/NATS/RabbitMQ) when cross-service integration begins or load requires decoupling.
4) Keep handlers idempotent and use Inbox for consumption accounting from day one.
5) For analytics later, add an analytics consumer that reads integration events (from Outbox/broker) and writes to an OLAP/TS store; see `@architecture/analytics.md`.


