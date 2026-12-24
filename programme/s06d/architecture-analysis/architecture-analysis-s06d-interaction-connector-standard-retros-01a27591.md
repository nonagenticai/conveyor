---
document_id: "01a27591-4857-751c-849a-596b6a1b661e"
version: 1
title: "Architecture Analysis — S06d Interaction Connector Standard (retrospective, 2026-11-29)"
project: "S06d"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:38:16.597098+00:00"
---

# Architecture Analysis — S06d Interaction Connector Standard (retrospective, 2026-11-29)
## Current state

In scope are `crates/actions/src/channel/{mod,command}.rs`, `crates/actions/src/channel/connectors/{mod,telegram,webhook}.rs`, `crates/actions/src/control/channels.rs`, the `Authority::Channel` and `machine_forbidden` rules in `invoke` and `spec`, the store modules for interaction, RBAC, channel and delivery, the single inbound route in `crates/api/src/routes/channels.rs`, and the dispatch and close worker in `apps/server/src/worker.rs`. Out of scope are per-connector environment variables, a se…

## Options considered

1. Record the delivered architecture as it stands and close the artefact gap through the standard's authored set (chosen; the retrospective's purpose).
2. Rebuild the member to a fresh design (refused: the product is delivered and its tests are the evidence).
3. Defer the artefact set to a later tranche (refused: the standard binds the close).

## Risks

- S06d-R1 — The close sweep's notification half can lose a closure notice
- S06d-R2 — A webhook sender can replay a command when a business refusal is read as a server failure
- S06d-R3 — Migration 0038 lifts FORCE RLS on membership for the service-identity backfill

## Dependency map

- S06d-D1 — S06d depends on S02, S04, S05, S06, S06b and S06c
- S06d-D2 — The standard is a prerequisite for every later interaction connector

The map is read from the member's register rows; the factory writes them before the close is attempted.
