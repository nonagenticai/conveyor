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

No approved scope baseline exists on the live record (`baselines.list` returns 0 rows), so no
change request can yet be raised against a baseline for CONTENT. `changes.request` requires an
approved scope baseline; the change gate is not reachable until #3896 records the baseline.

## Recorded changes and dispositions

| Change | Source | State |
|---|---|---|
| A3 re-baseline: project moved from tranche 15 to tranche 0 | `docs/plans/architecture/a3-remediation-plan.json` (`disposition: re-baselined`) | recorded in the plan; live baseline not approved |
| Scope baseline draft: requirements CON-01, RQ-08, deliverable `724327ce-b3e2-56ed-83fc-be2c8f937d8f`, 18 declared outputs | A3 plan project `01a289d0-b16c-77b5-adc0-faad7e8b5ead` | draft; approval pending #3896 |
| Tranche-15 exit text names CONTENT | absorbed slice #3896 (`seed/programme-definition.json`) | merged into the carrier branch |
| CONTENT.10 bound to `content_wp4.sh contentwp4.10` | absorbed slice #3897 | merged into the carrier branch; kept in the manifest and proof harness |
| CONTENT.4–13 bound to offline harnesses; evidence_class behavioural; scope map left empty, open gaps named | this delivery | in the carrier branch |

## Control

Any change to scope, schedule or cost after the baseline is approved is raised as a `change`
register row on the approved scope baseline and decided at its gate. Changes to the content
contract go through `docs/plans/content-production.md` and the design pack; changes to the
architecture register go through `docs/architecture/content/manifest.json`.
