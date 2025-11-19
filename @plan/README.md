## Implementation Plan Overview

This folder contains the delivery plan broken into phases. Each phase includes:
- Goal
- What is to be achieved (outcomes)
- Definition of Done
- Tasks (checklist)
- Testing and verification
- References to project docs and rules
- Time estimate

See `_template.md` for the structure used in each phase document.

### Phases

1) Phase 01 — Infra & Project Structure  
2) Phase 02 — Observability & Core Infra (Prometheus, Grafana, Loki, RabbitMQ, Keycloak)  
3) Phase 03 — Gateway (Traefik)  
4) Phase 04 — Service Skeletons (Permission, Assessment)  
5) Phase 05 — Common Packages (logging, events, envelopes)  
6) Phase 06 — Auth Service + Keycloak flows  
7) Phase 07 — Service Standardization (DB, queue, events)  
8) Phase 08 — Permission Service (roles, permissions, PDP API)  
9) Phase 09 — Questions Module  
10) Phase 10 — Question Bank  
11) Phase 11 — Assessment Management (sets, sections, configs)  
12) Phase 12 — Assessment Question Management  
13) Phase 13 — Attempt Module  
14) Phase 14 — Grading Module

### Status
- All phases are Planned. We will iterate sequentially unless blocked.

### Time Estimates (high-level)
- Phase 01: ~6h
- Phase 02: ~10h
- Phase 03: ~4h
- Phase 04: ~4h
- Phase 05: ~8h
- Phase 06: ~8h
- Phase 07: ~8h
- Phase 08: ~12h
- Phase 09: ~10h
- Phase 10: ~7h
- Phase 11: ~12h
- Phase 12: ~10h
- Phase 13: ~14h
- Phase 14: ~12h

Total estimate: ~125h.  
At 1.0–1.5 h/day → ~83–125 days (≈12–18 weeks). A safe plan is ~14–16 weeks including buffer.

### Notes
- Cross-cutting: testing, CI/local automation, schema/migrations, idempotency, tracing/metrics/logging hygiene should be enforced throughout, not deferred to the end.
- References to always-on rules are included per phase (see `.cursor/rules/*` and `@architecture/*` documents). 


