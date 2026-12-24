---
document_id: "01a2758f-cf73-7197-848d-a3741a7eab3e"
version: 1
title: "Acceptance criteria — S06c MCP Tasks (retrospective, 2026-11-28)"
project: "S06c"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:37:10.814691+00:00"
---

# Acceptance criteria — S06c MCP Tasks (retrospective, Phase G)

## Scenarios

The manifest `acceptance/programme/S06c.toml` carries seventeen rows: the closed project row, the approved frozen scope baseline, the charter asset and its gate, the declared and published closure output, a live board-approved delivery contract, the Phase-G review citing the published delegation, the closure gate by a distinct approver, the waivers, the PI cadence, the published PI plan and objectives, the WBS WSJF inputs, the demo credit, the tranche lesson, the product findings, the artefact standard and the rework resolution.

## Verify commands

`python3 scripts/rework-content-check.py --project S06c --content docs/evidence/rework/tranche-7/rework-content-S06c.json --snapshot /tmp/snap-7/data --wsjf 8,6,6,8 --closes true` proves the pack; `python3 scripts/rework-batch.py --tranche 7 --snapshot /tmp/snap-7/data --content-dir docs/evidence/rework --journal docs/evidence/rework/batch/tranche-7.jsonl --publish` applies it; `verify-project.py` renders `docs/evidence/rework/S06c.json` from the post-write snapshot.

## Results

The receipt is the result of record: one row per manifest check with its pass/fail and detail, rendered at the pinned snapshot `7e93a325f`. The gate is green only when every row passes and the receipt's `snapshot.git_sha` equals the pinned sha; a stale or red receipt is refused by `check-tranche-exit.py`.

## Status

Retrospective and closed. The project closes through its own closure gate after the receipt; the closure review is published as the project's declared closure output, and the pack's closure prose records what the manifest's checks accept.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a2290b-e23b-7384-8666-0f13f7fe98c0.html`.
