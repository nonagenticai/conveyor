---
document: BLOG-PROGRAMME/change-control
version: 1
status: draft
project: BLOG-PROGRAMME
category: change-control
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: change-control
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Change control

## State

Read on 2026-12-30: the scope baseline `01a2c1c8-29cf-7ae9-bd51-c8b932db8736` is approved and frozen
(2026-12-29), so changes to scope, schedule and cost now go through `changes.request`. One change is
recorded, `01a2c1fa-a8c0-74e9-9c28-73c9ffd0e938`, approved at gate
`01a2c1fa-a9ab-7ba4-88ac-eb2a2b2b5118`. It records the change-control entry itself and alters no scope,
schedule or cost.

## Recorded changes and dispositions

| Change | Source | State |
|---|---|---|
| A3 re-baseline: project moved from tranche 15 to tranche 0 | `docs/plans/architecture/a3-remediation-plan.json` (`disposition: re-baselined`) | recorded in the plan; live scope baseline approved 2026-12-29 |
| Scope baseline: requirements CON-01, RQ-08, RQ-13, deliverable `a84b6841-10c7-5f67-81c2-cefe3840fe26`, 18 declared outputs | A3 plan project `01a24d28-ff17-713e-9270-5e00b83ee86a` | approved on the live record 2026-12-29 |
| Architecture contract `statement_of_intent` `01a2b65a-f579-7d31-a18e-c11e47c4026d` | live `architecture.contracts` | draft version 1, unapproved |
| Delivery contract `01a2c215-667b-75b1-a38b-5fe53f47ab32` | live `architecture.contracts` | live, approved 2026-12-29 |
| P2 output commit provenance gap | `docs/evidence/rework/BLOG-PROGRAMME/p2-provenance-gap.json` | OPEN; the file names #2918 as owner, and that GitHub issue is closed |

## Control

Any change to scope, schedule or cost is raised as a `change`
register row on the approved scope baseline and decided at its gate. Changes to the blog content
contract go through `B09-content-contract.md` and the plan set `docs/plans/blog/`; changes to the
architecture register go through `docs/architecture/blog-programme/manifest.json`.
