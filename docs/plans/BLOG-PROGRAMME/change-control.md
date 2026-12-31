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

No approved scope baseline exists on the live record (`baselines.list` returns 0 rows), so no
change request can yet be raised against a baseline for BLOG-PROGRAMME. `changes.request` requires an
approved scope baseline; the change gate is not reachable until #3879 records the baseline.

## Recorded changes and dispositions

| Change | Source | State |
|---|---|---|
| A3 re-baseline: project moved from tranche 15 to tranche 0 | `docs/plans/architecture/a3-remediation-plan.json` (`disposition: re-baselined`) | recorded in the plan; live baseline not approved |
| Scope baseline draft: requirements CON-01, RQ-08, RQ-13, deliverable `a84b6841-10c7-5f67-81c2-cefe3840fe26`, 18 declared outputs | A3 plan project `01a24d28-ff17-713e-9270-5e00b83ee86a` | draft; approval pending #3879 |
| Architecture contract `statement_of_intent` `01a2b65a-f579-7d31-a18e-c11e47c4026d` | live `architecture.contracts` | draft version 1, unapproved |
| P2 output commit provenance gap | `docs/evidence/rework/BLOG-PROGRAMME/p2-provenance-gap.json` | OPEN, owned by #2918 |

## Control

Any change to scope, schedule or cost after the baseline is approved is raised as a `change`
register row on the approved scope baseline and decided at its gate. Changes to the blog content
contract go through `B09-content-contract.md` and the plan set `docs/plans/blog/`; changes to the
architecture register go through `docs/architecture/blog-programme/manifest.json`.
