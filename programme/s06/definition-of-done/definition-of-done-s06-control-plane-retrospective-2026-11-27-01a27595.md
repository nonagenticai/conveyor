---
document_id: "01a27595-005d-72ac-a4e8-8b1fc3bb7881"
version: 1
title: "Definition of done — S06 Control Plane (retrospective, 2026-11-27)"
project: "S06"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:45:29.384697+00:00"
---

# Definition of done

## Acceptance criteria

| Criterion | Verify command | Result | Status |
|---|---|---|---|
| the seven artefact bodies exist and are linked | `rework-content-check.py --project S06` and `verify-project.py --project S06` | the pack validates; the receipt renders the artefact checks | met at the pack, receipt at the factory |
| the registers carry the member's risks and issues | the same checker | five register kinds present | met at the pack |
| the Phase-G review records its level honestly | the pack's `review` body | `non_conformant` until the gate runs | met at the pack |
| the project stays active | `--closes false` for this member | S06 is active in the record | met |
| the receipt is green at the factory's snapshot | `check-tranche-exit.py --tranche 5` | not claimed before the factory run | not run |

## Evidence at completion

| Criterion | Command | Result | Date |
|---|---|---|---|
| pack validity | `python3 scripts/rework-content-check.py --project S06 --content docs/evidence/rework/tranche-5/rework-content-S06.json --snapshot <snap>/data --wsjf 9,13,8,6 --closes false` | exit 0 | 2026-11-29 |
| receipt | `python3 scripts/verify-project.py --project S06 --snapshot <snap>/data` | rendered at the factory's snapshot | pending the factory run |

## Repo gate

The repository's preflight is the compile and lint verdict; the PR's public CI is the final gate. No test is skipped to make the gate green.

## Merge and closure

One PR closes the tranche-5 unit. S06 stays active: its slice gate has no recorded run, and this rework records that rather than closing it.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #4 — S06 — one shared decision boundary; Telegram sender identity
  - #604 — bug: the multicast approval test times out at 10 s under full-suite load
  - #952 — programme: tranche 8 — S06d, S13, S19 packs, readiness and S13's workflow catalogue
  - #1197 — governance: the sole-holder waiver — a one-human tenant decides its own gates, recorded (S06)
  - #1198 — approvals: the sole-holder waiver is visible and settable in the app and the walk (S06 UI)
- This document's published page: `docs/design/docs/output-01a2282c-6267-75ff-a2f8-67562e68ed07.html`.
