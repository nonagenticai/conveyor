---
document_id: "01a27588-a4a9-732f-bba1-3c9940bb97f3"
version: 1
title: "Definition of Done — T13 Tool platform"
project: "T13"
unit: "T13"
category: "definition-of-done"
published_at: "2026-12-14T17:31:43.511955+00:00"
---

# Definition of Done — T13 Tool platform

## Acceptance criteria

The `acceptance/programme/T13.toml` gate executes green: a bound job calls coding through the
broker; a `tool_call` is recorded; a destructive call without the configured approvals is
refused; schema-invalid input is refused before the backend call; the storage adapter round-trips
a tenant-prefixed object with no S3 key in the prompt (partial — adapter-level only).

## Evidence at completion

The acceptance receipt (`verify-project.py --project T13`) at the deployed sha; the published
closure review with its per-clause verdicts and its seven named open items; the three
architecture artefacts' evidence (catalogue suite, broker tests, storage tests); CI at the merge
sha (`ci` and `merge_group` runs).

## Repo gate

`cargo fmt --all -- --check`, `cargo metadata --locked`, the repository's preflight, and the
PR's CI suite; CodeQL, delivery, board and issue-registry on the merge.

## Merge and closure

Issue #76 closed by PR #352's `Closes`; the close gate decided by a distinct approver; the
closure review published before the close; the tranche-3 review reads the receipt at the
snapshot's head sha.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #76 — T13 — Tool platform
  - #556 — add: bound toolkits reach the agent executor
  - #557 — add: binding and catalogue actions, and the full published tool contract
  - #630 — T18-3c: the run inspector's executor kind, binding pin and tools panel
  - #778 — T13 — a missing operation opens a tool request; publish rebinds the step
  - … and 11 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a2221d-fea3-71c9-8cb6-fc86cd9f2817.html`.
