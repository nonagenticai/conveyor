---
document: merqi/M1-drop-register
version: 1
status: draft
project: M1
category: decision
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# M1 — drop register

The capabilities the audit recommends **not carrying into conveyor**. This is not a decommission
record: D4 leaves the old applications running and untouched. A row is a recommendation until the
owner signs it. **Every signature below is `pending`; no session has written or may write a
signature.**

## 1. Register (9 rows)

| ID | Inventory row | Capability | Evidence | Signature |
|---|---|---|---|---|
| DR-01 | CI-D20 | the Studio SPA | the Studio SPA is not a target (D2, 2026-12-04; `docs/plans/05-W2V-ABSORPTION.md` §2) | signature: pending |
| DR-02 | CI-D21 | app-inspection service | owner ruling 2026-11-15: deferred outright, never worked live (`docs/plans/04-TOOL-ESTATE-INVENTORY.md` §7.1; `05` §2); U6 must not resurrect it (`08-W2V-GAP-REGISTER.md` §3 U6 risk R3) | signature: pending |
| DR-03 | CI-D22 | image/video generation fan-out service | model-server boundary (`05` §2, §5): the hosts stay external HTTP; conveyor carries `media.generate_image` and `media.generate_video` clients | signature: pending |
| DR-04 | CI-D23 | video-publish operation (w2v) | no measured consumer (`05` §2); conveyor `youtube.*` carries publish | signature: pending |
| DR-05 | CI-D24 | website-redesign service | subsumed by the site-analysis family (`05` §2); conveyor `produce.redesign` carries the capability | signature: pending |
| DR-06 | CI-D25 | six predecessor microservices | archived before the programme (`05` §2): analyzer, brand, critique, review, narrative, script | signature: pending |
| DR-07 | CI-D26 | shared Python library of the w2v stack | dissolved into existing crates; no destination of its own (`05` §2) | signature: pending |
| DR-08 | CI-D27 | the orchestrator service itself (scheduler, run store, API) | D2 and `04` §6: the orchestrator is not a target; its procedures convert to rows and its scheduler is not carried | signature: pending |
| DR-09 | CI-D28 | thin speech fan-out service | model-server boundary (`05` §2, §5); conveyor `produce.speech` carries synthesis | signature: pending |

## 2. Sign-off rule

The owner signs each row at the tranche-14 review (`M0/analysis-plan.md` §5: the audit is done when
the owner has signed the drop register). A signature replaces `pending` with the owner's recorded
decision outside this unit; this repository records the pending state only. Until then the
capability is **not** dropped — it is a recommendation, and the disposition register records `drop`
so M2 neither designs it in nor silently omits it.
