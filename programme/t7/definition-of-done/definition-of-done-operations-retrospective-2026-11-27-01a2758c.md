---
document_id: "01a2758c-e077-7151-83e8-669327ed8cf7"
version: 1
title: "Definition of done — Operations (retrospective, 2026-11-27)"
project: "T7"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:35:18.678188+00:00"
---

# Definition of done

## Acceptance criteria

| Criterion | Verify command | Result | Status |
|---|---|---|---|
| the artefact set exists and is linked | `rework-content-check.py --project T7` and `verify-project.py --project T7` | the pack validates; the receipt renders the artefact checks | met at the pack, receipt at the factory |
| the registers carry the member's risks and issues | the same checker | five register kinds present | met at the pack |
| the contract and review are authored | the pack's `soaw`, `delivery_contract` and `review` bodies | each carries its required headings | met at the pack |
| the project's status is the manifest's | `--closes true` | closure and closure review authored | met at the pack |
| the receipt is green at the factory's snapshot | `check-tranche-exit.py --tranche 5` | not claimed before the factory run | not run |

## Evidence at completion

| Criterion | Command | Result | Date |
|---|---|---|---|
| pack validity | `python3 scripts/rework-content-check.py --project T7 --content docs/evidence/rework/tranche-5/rework-content-T7.json --snapshot <snap>/data --wsjf 10,9,8,6 --closes true` | exit 0 | 2026-11-29 |
| receipt | `python3 scripts/verify-project.py --project T7 --snapshot <snap>/data` | rendered at the factory's snapshot | pending the factory run |

## Repo gate

The repository's preflight is the compile and lint verdict; the PR's public CI is the final gate. No test is skipped to make the gate green, and the pack edits no acceptance manifest.

## Merge and closure

One PR closes the tranche-5 unit. The project closes with its closure and closure review once the factory snapshot is green; the receipt and the tranche exit are the gate.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #78 — T7 — Operations
  - #170 — ops: the Kubernetes read family — a conveyor client and the ops.* reads
  - #171 — ops: the gated write set — restart, scale, rollback behind approvals
  - #172 — ops: host control — a fixed-verb agent and the systemctl actions
  - #1344 — record: S15 — the 2 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a22851-5d3b-763c-b596-327820b571ef.html`.
