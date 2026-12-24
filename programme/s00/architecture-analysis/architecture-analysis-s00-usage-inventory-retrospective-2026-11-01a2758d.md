---
document_id: "01a2758d-ffca-7230-b62e-38e8f00051cd"
version: 1
title: "Architecture analysis — S00 usage inventory (retrospective, 2026-11-26)"
project: "S00"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:40:33.511317+00:00"
---

# Architecture analysis — S00 usage inventory (retrospective, 2026-11-26)

## Current state

The estate had four overlapping surfaces with no single record of use. The served sets were
measurable but the usage was not: fr's `served-spec.lock.json` (785 operations / 616 paths) proves
what exists, not what is called; RM's 314 decorators and Planka's 67 paths are the same class of
evidence; n8n's active workflows prove which operations a live flow reaches. Counts prove a table is
real and nothing about route use, and Planka's five test cards prove nothing at all.

## Options considered

1. **Port the full surface.** Rejected: it rebuilds operations with zero usage, against D2/R5
   (zero-usage surface is dropped, not ported) and against the owner's scope decisions D12/D14.
2. **Port only what the served specs declare.** Rejected: it drops handlers that are reachable and
   called but absent from the spec — fr's route files carry handlers outside the lock.
3. **Measure from durable and sampled evidence and publish one signed inventory (chosen).** Every
   surface is classified `used`, `rare`, `unused` or `dropped` with its evidence class; a `used` row
   needs class A, or repeated class B; `dropped` rows carry a decision or replacement.

## Risks

- A sample that misses a quarterly caller silently drops a used operation. Mitigation: A-class
  evidence alone makes `used`; B-only `used` rows are re-sampled and demoted if they do not repeat;
  every Loki zero needs a positive control, else the row is `query_failed`, never `unused`.
- A decision-dropped surface may still receive live traffic after sign-off. The risk row records it
  and the acceptance chain names the caller to retire.
- The inventory is a dated record: the 2026-11-07/08 windows cannot be re-measured.

## Dependency map

- **Upstream:** fr (served spec + live OpenAPI), RM (routers + mount map), Planka (openapi + DB),
  n8n (workflow nodes + `execution_entity`), Loki (istio-proxy samples), Keycloak (clients).
- **Downstream:** every later slice consumes `parity_ids` from `parity/parity.yaml`; S12 consumes the
  UI boundary; S14's cutover gates on 100 % of `used` and on no `dropped` id being built.
