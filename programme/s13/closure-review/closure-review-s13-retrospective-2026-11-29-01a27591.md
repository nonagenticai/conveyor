---
document_id: "01a27591-de34-725c-99a2-7b11748e1daa"
version: 1
title: "Closure review — S13 (retrospective, 2026-11-29)"
project: "S13"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:38:42.997029+00:00"
---

# Closure Review — S13 Process Engine, Judge, Map and Care-Bus (retrospective, 2026-11-28)

## Outcome vs acceptance

The outcome is the process model as the executor. Against the plan's §7 gate, the process limb, the judge ladder, the run tree, the catalogue, the dispositions, the trace and the session-2 checks are recorded as green at 2026-11-10; the bus limb is proved in CI because the build host has no Redis, and the judge's live call is unproved because the local proof uses a stub. The retrospective level is compliant for the record set because the pack supplies the lifecycle and the receipt is green on every check the manifest can run, with the unproved halves named here rather than absorbed.

## Evidence

The evidence is the test binaries the plan names, the generated 280-entry `seed/processes/manifest.yaml`, the 348-row `parity/n8n-dispositions.tsv` with no delta row, the record in `docs/evidence/S13-ENGINE.md`, and the seventeen checks in `acceptance/programme/S13.toml`. The bus test's CI-only nature is itself evidenced by its fail-closed design and by the build host's lack of Docker and Redis, which the plan states.

## Open items

`v1-s13-1` is open: `seed/processes/workflows/` is not shipped, and the route is a minimal catalogue with a test or a withdrawn built claim, with the ledger resolved_by requiring commit, test and evidence. The first live laya call has not pinned the request shape. The bus proof lives in CI rather than beside the build. The map's live-status source and the tenant map node remain the plan's open questions with defaults.

## Decision

Close the record set as compliant and keep the project closed, with `v1-s13-1` carried as an open P1 code finding outside this pack's power to resolve, and with the live laya call and the CI-only bus proof recorded as proof qualifications. The decision asserts that the lifecycle record now exists and is proved at the snapshot; it does not assert that the reusable workflow catalogue has shipped.
