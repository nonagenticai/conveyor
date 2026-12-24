---
document_id: "01a27599-5dd2-7638-8b77-d408684b9a49"
version: 1
title: "Definition of Done — T15 Tool authoring and BYO (retrospective, 2026-11-28)"
project: "T15"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:43:43.595060+00:00"
---

# Definition of Done — T15 Tool authoring and BYO (retrospective, 2026-11-28)

## Acceptance criteria

One row per gate criterion A1–A4 and design scenario A5–A8, each keyed to its test or its named residual. A unit is done only when every row has a result at the merge head; a suite green on a different revision is not the evidence, and a residual is recorded as open rather than counted as a pass.

## Evidence at completion

The command, its result and the merge SHA per row. A1–A7 carry their merged test names at PR #666 (merge `a2ef9194eb2c`, checks all SUCCESS); A8 carries the 3.1 samples and the uncreated `openapi31.rs` fixture as an open risk. The closure review records the same rows, and the receipt at execution is the executable proof against the manifest.

## Repo gate

The repository's GitHub-hosted preflight is the compile and lint verdict; the PR's public CI is the final gate. The merged suites are the two test binaries named in the acceptance rows, and no test is skipped, quarantined or weakened to make the gate green. The retired rbuild command is not re-run or claimed.

## Merge and closure

PR #666 closed issue #86 at merge `a2ef9194eb2c`; the branch was deleted after the merge. The project row is closed with measured status built and the published closure review `01a2121b-2e58-7407-84a3-3329dc2c1a8c`. The receipt on `acceptance/programme/T15.toml` is re-read at the execution snapshot after tranche 12 is authorised, and the tranche exit reads the same snapshot.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #86 — T15 — Tool authoring and BYO
  - #961 — programme: tranche 12 — T15 pack, readiness and its closure record
- This document's published page: `docs/design/docs/output-01a22c6e-cfd1-74e5-9738-3bbaa262c14d.html`.
