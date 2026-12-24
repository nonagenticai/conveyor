---
document_id: "01a27590-4577-7334-b339-f4d4b8a208c4"
version: 1
title: "Acceptance criteria — S15 Capability, Knowledge and Memory (retrospective, 2026-11-28)"
project: "S15"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:37:29.532960+00:00"
---

# Acceptance criteria — S15 Capability, Knowledge and Memory (retrospective, Phase G)

## Scenarios

The manifest `acceptance/programme/S15.toml` carries sixteen rows for an active project: the active row, the approved frozen scope baseline, the charter asset, the live board-approved contract, the Phase-G review citing the published delegation, the waivers, the PI cadence, the published PI plan and objectives, the WBS WSJF inputs, the demo credit, the tranche lesson, the product findings, the artefact standard and the rework resolution. There is no closure row: the manifest pins the project active.

## Verify commands

`python3 scripts/rework-content-check.py --project S15 --content docs/evidence/rework/tranche-7/rework-content-S15.json --snapshot /tmp/snap-7/data --wsjf 10,8,7,13 --closes false` proves the pack; the factory command in the unit issue applies it with `--keep-active`; `verify-project.py` renders `docs/evidence/rework/S15.json` from the post-write snapshot.

## Results

The receipt is the result of record: one row per manifest check, rendered at the pinned snapshot `7e93a325f`. Its gate is green only when every row passes; the `consistent` review level and the open step-5 product findings are visible in the review evidence rather than hidden by the verdict.

## Status

Active by design. The project does not close in this tranche: step 5's seven actions and the pack-bound retrieval and run-transactional memory proofs are open work, and the slice lane #9 (PR #949) still moves the product. The receipt is the lifecycle record the product's own acceptance is re-read against when that lane settles.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #9 — S15 — live strata proof and native memory provenance
  - #969 — S15: prove the memory write'\''s transaction boundary and amend the gate
- This document's published page: `docs/design/docs/output-01a22911-517d-73f3-a7ea-90784026c746.html`.
