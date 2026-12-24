---
document_id: "01a27597-db7a-727f-aef8-3207e5f18ea3"
version: 1
title: "Architecture Design — S12 UI Build-out (retrospective, 2026-11-28)"
project: "S12"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:42:01.631397+00:00"
---

# Architecture design

## Context and boundary

S12 owns the web app: the shell, the screen modules and the Playwright suite. It owns no table, action or event; every write is an action invocation and every read is a declared projection. The workflow editor is S13's, not a twelfth row, and the V2 destinations are T18's; this design covers the 22 declared S12 rows.
## Aggregates, tables and actions

S12 adds no aggregate, table, action or event — a deliberate empty set recorded in the plan's decisions. The app consumes the registry: boards, cards, approvals, requirements, processes, evals, benchmarks and inference views are served by the slices that own them. The only state the app holds is view state, and the SSE subscription is a reader of the same projections.
## Decisions

One app, one tenant population, cutover by host. No screen calls the database. No screen renders a fixture in production. The copilot screen is declared by S10 and recorded as a CONTRACT-CHANGE REQUEST rather than self-approved. The suite runs the real binary; the dev cookie is dev-only and the deployed run uses the OIDC helper.
## Acceptance

A1–A5 of the acceptance document. All five are met at `9ef678e0f`; A2, the gate, is repaired by #965, and this pack carries the closure and its review.
## Architecture artefacts

The seven A–D artefacts: the stakeholder map, the driver and requirements catalogs, the solution concept, the capability map, the data catalog and the technology standards catalog. The data catalog is the record of what the app renders; the requirements catalog carries the gate and its measurement.
