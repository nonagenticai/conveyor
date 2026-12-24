---
document_id: "01a27599-989c-71ad-90d6-0bcad499fe04"
version: 1
title: "Acceptance criteria — T12 One organisation loop (retrospective, 2026-11-28)"
project: "T12"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:44:01.573779+00:00"
---

# Acceptance criteria — T12 One organisation loop (retrospective, 2026-11-28)

## Scenarios

P1 request → PM: a governed project with charter, WBS and baseline exists and the PM approval is refused without it. P2 PM → delivery: each card names a binding, inputs and acceptance and carries one live run. P3 delivery → coach: one coach card, one triage, one remedy, and a repeat escalates. P4 coach → kata: six Gets, an evidence set and a prediction, and a second kata is refused. P5 kata → development: a development project or a config change, with no self-approval. P6 development → deploy: lane, CI, review, merge, digest deploy, rollback and health. P7 deploy → incident: one incident card and an approved `ops:write` after a dry run. P8 incident → lesson: two refs and review promote, and a one-off stays a runbook change. P9 all audited: one `audit_event` per transition with tenant, actor kind and evidence ref. P10 within budget: an over-budget call refused before the call, with cost from the ledger. P11 architecture and benefit: a delivery project without a live contract is refused, and a benefit carries both measurements. P12 buildout under the capability.

## Verify commands

The harness command is `cargo test -p conveyor-server --test organisation_loop`. The deployment probe is `curl -fsS https://<deployed-host>/health` at tag `sha-64f3d6e` (digest `sha256:84c75723…`, 2026-11-24T21:00:07Z). The compile verdict is the repository's GitHub-hosted preflight.

## Results

The harness exists and PR #670 merged as `64f3d6e`. The record's evidence document states the loop is constructed and proven in the harness and that the acceptance is open: P7's live half was not exercised (owner ruling 2026-11-24), the rollback exercise was not run, the budget refusal observed is the inference router's rather than a conveyor-side gate, and no live benefit delta is claimed. Those four are the open items the closure review carries.

## Status

The acceptance is open, and this document does not claim it met. The tranche-13 authorisation is #755's; until the tranche-12 review records continue, `project_in_unauthorised_tranche:T12` stays open and the factory may not run.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #88 — T12 — One organisation loop (the acceptance of V2)
  - #968 — programme: tranche 13 — T12 pack, readiness and its closure record
- This document's published page: `docs/design/docs/output-01a22d29-60c9-73a6-b7d6-d905ad9f625b.html`.
