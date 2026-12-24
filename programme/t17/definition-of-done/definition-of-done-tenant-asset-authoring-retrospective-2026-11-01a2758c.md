---
document_id: "01a2758c-7da2-74af-bce3-1b902c3f3fd5"
version: 1
title: "Definition of done — Tenant asset authoring (retrospective, 2026-11-27)"
project: "T17"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:35:01.582262+00:00"
---

# Definition of done

## Acceptance criteria

| Criterion | Verify command | Result | Status |
|---|---|---|---|
| the artefact set exists and is linked | `rework-content-check.py --project T17` and `verify-project.py --project T17` | the pack validates; the receipt renders the artefact checks | met at the pack, receipt at the factory |
| the registers carry the member's risks and issues | the same checker | five register kinds present | met at the pack |
| the contract and review are authored | the pack's `soaw`, `delivery_contract` and `review` bodies | each carries its required headings | met at the pack |
| the project's status is the manifest's | `--closes false` | the manifest pins active | met at the pack |
| the receipt is green at the factory's snapshot | `check-tranche-exit.py --tranche 5` | not claimed before the factory run | not run |

## Evidence at completion

| Criterion | Command | Result | Date |
|---|---|---|---|
| pack validity | `python3 scripts/rework-content-check.py --project T17 --content docs/evidence/rework/tranche-5/rework-content-T17.json --snapshot <snap>/data --wsjf 6,5,5,6 --closes false` | exit 0 | 2026-11-29 |
| receipt | `python3 scripts/verify-project.py --project T17 --snapshot <snap>/data` | rendered at the factory's snapshot | pending the factory run |

## Repo gate

The repository's preflight is the compile and lint verdict; the PR's public CI is the final gate. No test is skipped to make the gate green, and the pack edits no acceptance manifest.

## Merge and closure

One PR closes the tranche-5 unit. The project stays active: its manifest pins the status, so this rework records the lifecycle set without claiming a closure.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #87 — T17 — Tenant asset authoring
  - #629 — T18-3b: the Authoring destination live over T17's authoring.* actions
  - #655 — add: the authoring intake queue read (authoring.intakes)
- This document's published page: `docs/design/docs/output-01a22849-4632-7074-8b8f-5f31449f3c8a.html`.
