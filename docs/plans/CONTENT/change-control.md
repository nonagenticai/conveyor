---
document: CONTENT/change-control
version: 1
status: draft
project: CONTENT
category: change-control
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: change-control
phase: a
plateau: psa
---

# CONTENT — Content production — Change control

## State

Read on 2026-12-30: the scope baseline `01a2c1c9-3930-746d-9149-c6aa50ff0577` is approved and frozen
(2026-12-29), so changes to scope, schedule and cost now go through `changes.request`. One change is
recorded, `01a2c1fb-1545-7769-b9d4-2c08d1a15aa2`, approved at gate
`01a2c1fb-1631-7b24-998a-0823fdfaf1af`. It records the change-control entry itself and alters no scope,
schedule or cost.

## Recorded changes and dispositions

| Change | Source | State |
|---|---|---|
| A3 re-baseline: project moved from tranche 15 to tranche 0 | `docs/plans/architecture/a3-remediation-plan.json` (`disposition: re-baselined`) | recorded in the plan; live scope baseline approved 2026-12-29 |
| Scope baseline: requirements CON-01, RQ-08, deliverable `724327ce-b3e2-56ed-83fc-be2c8f937d8f`, 18 declared outputs | A3 plan project `01a289d0-b16c-77b5-adc0-faad7e8b5ead` | approved on the live record 2026-12-29 |
| CONTENT named in the tranche-0 projects | `seed/programme-definition.json` | on `main`; `check-content-plan.py --continuity` checks it. The change of slice #3896 (`c9491467ab`), which named CONTENT in the tranche-15 exit text, is not on `main` |
| CONTENT.10 bound to `content_wp4.sh contentwp4.10` | slice #3897 | in the manifest and the proof harness; the check now also requires the CI evidence pin |
| CONTENT.4–11 and .13 bound to offline harnesses, CONTENT.12 to its checker; evidence_class behavioural | `5271e6eaa0` (#4338) | on `main` |
| CONTENT.1–11 and .13 require the CI evidence pin; scope map empty, open gaps named | issue #4451 | in the #4451 change |

## Control

Any change to scope, schedule or cost is raised as a `change`
register row on the approved scope baseline and decided at its gate. Changes to the content
contract go through `docs/plans/content-production.md` and the design pack; changes to the
architecture register go through `docs/architecture/content/manifest.json`.
