## Timeline & Capacity Plan

Assuming 1.0–1.5 hours per day:

- Phase 01 — Infra & Project Structure: ~6h → ~4–6 days
- Phase 02 — Observability & Core Infra: ~10h → ~7–10 days
- Phase 03 — Gateway (Traefik): ~4h → ~3–4 days
- Phase 04 — Service Skeletons: ~4h → ~3–4 days
- Phase 05 — Common Packages: ~8h → ~6–8 days
- Phase 06 — Auth Service + Keycloak: ~8h → ~6–8 days
- Phase 07 — Service Standardization: ~8h → ~6–8 days
- Phase 08 — Permission Service: ~12h → ~8–12 days
- Phase 09 — Questions Module: ~10h → ~7–10 days
- Phase 10 — Question Bank: ~7h → ~5–7 days
- Phase 11 — Assessment Management: ~12h → ~8–12 days
- Phase 12 — Assessment Question Management: ~10h → ~7–10 days
- Phase 13 — Attempt Module: ~14h → ~10–14 days
- Phase 14 — Grading Module: ~12h → ~8–12 days

Total estimate: ~125 hours → ~83–125 days at 1.5–1.0 h/day  
Calendar time: ~12–18 weeks. With buffer, plan for ~14–16 weeks.

### Notes & Suggestions
- Keep cross-cutting concerns “always on”: schema/migrations, idempotency, observability instrumentation, testing scaffolding.
- Consider adding lightweight local automation (Makefile or Taskfile) to reduce daily setup overhead.
- Revisit estimates after Phase 02 and Phase 04 once local dev feedback is in.


