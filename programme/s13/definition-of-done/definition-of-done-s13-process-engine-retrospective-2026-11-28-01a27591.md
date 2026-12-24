---
document_id: "01a27591-c3f6-71b5-8f17-645e99819e2e"
version: 1
title: "Definition of Done — S13 Process Engine (retrospective, 2026-11-28)"
project: "S13"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:38:36.870538+00:00"
---

# Definition of Done — S13 Process Engine (retrospective, 2026-11-28)

## Acceptance criteria

The 17 checks in `acceptance/programme/S13.toml` are the record gate: the project row, the approved baseline, the charter, the closure outputs, the delivery contract, the Phase-G review, the closure gate, waivers, the PI cadence, plan and objectives, lessons, the WSJF inputs, demo credits, product findings, the artefact standard and the rework resolution. The §7 process gate is the product gate, and both are read at the pinned snapshot.

## Evidence at completion

The evidence is the test binaries the plan names, the generated 280-entry `seed/processes/manifest.yaml`, the 348-row `parity/n8n-dispositions.tsv` with no delta row, the record in `docs/evidence/S13-ENGINE.md`, and the closed project row with its charter, baseline, artefacts, registers, contract and closure review published by this pack.

## Repo gate

The repository gate is the §7 command block against a migrated and seeded database, plus the project's preflight and the PR's CI for the compile verdict. The bus delivery test is CI-only here; the local gate therefore records that limb as proved in CI, not on the build host, and it never reports a skip as a pass.

## Merge and closure

The unit lands as one issue, one branch and one PR under the repository's delivery contract; the closure is decided by an approver other than the requester, and the rework pack supplies the lifecycle the closed row was missing. `v1-s13-1` stays open against the code, and its resolution is a shipped minimal workflow catalogue with a test or the withdrawal of the built claim, carried in the ledger with commit, test and evidence.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #7 — S13 — the stage editor and the retirement-gate cleanup (W4/W5 done)
  - #136 — bus_delivery: the Redis-loss test wipes its siblings' streams (flaky checks)
  - #179 — engine: err.card must not coach a coach — cap the recursion and skip closed projects
  - #198 — engine: the laya judge request does not match the service contract (422)
  - #620 — fix: completions.create accepts the null replay content an OpenAI client sends
  - … and 2 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22937-e36c-74c9-af6c-ee58eabb64d8.html`.
