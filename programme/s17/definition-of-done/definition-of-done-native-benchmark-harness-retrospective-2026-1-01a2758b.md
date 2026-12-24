---
document_id: "01a2758b-ee8f-72f5-8bbe-5cb41a845810"
version: 1
title: "Definition of done — Native benchmark harness (retrospective, 2026-11-27)"
project: "S17"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:34:46.022739+00:00"
---

# Definition of done

## Acceptance criteria

| Criterion | Verify command | Result | Status |
|---|---|---|---|
| the artefact set exists and is linked | `rework-content-check.py --project S17` and `verify-project.py --project S17` | the pack validates; the receipt renders the artefact checks | met at the pack, receipt at the factory |
| the registers carry the member's risks and issues | the same checker | five register kinds present | met at the pack |
| the contract and review are authored | the pack's `soaw`, `delivery_contract` and `review` bodies | each carries its required headings | met at the pack |
| the project's status is the manifest's | `--closes false` | the manifest pins active | met at the pack |
| the receipt is green at the factory's snapshot | `check-tranche-exit.py --tranche 5` | not claimed before the factory run | not run |

## Evidence at completion

| Criterion | Command | Result | Date |
|---|---|---|---|
| pack validity | `python3 scripts/rework-content-check.py --project S17 --content docs/evidence/rework/tranche-5/rework-content-S17.json --snapshot <snap>/data --wsjf 6,8,8,8 --closes false` | exit 0 | 2026-11-29 |
| receipt | `python3 scripts/verify-project.py --project S17 --snapshot <snap>/data` | rendered at the factory's snapshot | pending the factory run |

## Repo gate

The repository's preflight is the compile and lint verdict; the PR's public CI is the final gate. No test is skipped to make the gate green, and the pack edits no acceptance manifest.

## Merge and closure

One PR closes the tranche-5 unit. The project stays active: its manifest pins the status, so this rework records the lifecycle set without claiming a closure.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #11 — S17 — live sandbox lifecycle and the gold/empty controls
  - #635 — fix(server): grade the baseline arm's produced patch
- This document's published page: `docs/design/docs/output-01a22841-2df0-7798-bfc0-0148319c7136.html`.
