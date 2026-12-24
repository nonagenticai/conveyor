---
document_id: "01a27598-bb8b-7290-8f4f-e0daac293c6e"
version: 1
title: "Definition of done — T6 Development project (retrospective, 2026-11-28)"
project: "T6"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:43:02.622852+00:00"
---

# Definition of done — T6 Development project (retrospective, 2026-11-28)

## Acceptance criteria

All six criteria are evidenced at their merge heads: AC1–AC5 by the named tests, AC4 additionally by the 2026-11-27 live rollback, and AC6 by the coverage check at `7d5ef094`. A criterion without a named test is not done, whatever the prose says.

## Evidence at completion

The evidence is `crates/actions/tests/development_project.rs`, migration `0068_development_project.sql`, the merges `00094194130b2e652a2c62fe1f0c11ccfa3e3fdb` (PR #658) and `a8c22f8e3401d66f2e2f00d579ee00d73b7775b3` (PR #672), and `docs/evidence/2026-11-27-rollback-migration-boundary.md`.

## Repo gate

The compile and lint verdict is the repository's GitHub-hosted preflight; the targeted suite runs through the sanctioned route. No local cargo build is a gate, and the closure does not claim one.

## Merge and closure

The delivery merged and the project closes in tranche 11 through its closure gate: the closure review is published with its four sections, the manifest states `closed`, and the receipt is green at the pinned snapshot. The applier gap is recorded as other scope.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #80 — T6 — Development project
  - #963 — programme: tranche 11 — S14, T6, T8 packs, readiness and the two closures
  - #1333 — record: T19F — the 3 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a22ba4-f0c7-76d6-b193-76ca1aa20de7.html`.
