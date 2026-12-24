---
document_id: "01a27597-a128-7698-99a9-36dae3e1aeb3"
version: 1
title: "GEMBA-WALK — Project baseline"
project: "GEMBA-WALK"
unit: ""
category: "project-baseline"
published_at: "2026-12-14T17:41:44.877244+00:00"
---

# GEMBA-WALK — Project baseline

## Scope

The scope baseline freezes the route and action census at `docs/evidence/walk-census.json`: 56 route
patterns and 638 actions (610 attributes and 28 manual registrations), the seven wings and their
destinations, the retained V1 surfaces, the game-host dispatch and boundary, the parity instrument,
the accessibility and performance budgets, and the P6 gate. It also freezes the document set and
the ten artefact instances this unit publishes, and the game layer the owner directed on 2026-11-30
(the U15 change request). A scope change cites this baseline and is decided by a seat other than the
requester; it is never a silent edit.

## Schedule

The schedule is stage order and gates, not calendar dates: the foundation (G0: serving, identity,
instrument, Portfolio) -> the wings S1–S3 (reads and writes by destination) -> S4 (retained V1, the
slice-gate audit, the P6 gate and the closure evidence) -> #1062 (the fourteen documents and the ten
instances) -> U13/U14 (the deferred reachability and slop units) -> U15–U18 (the game layer) -> U11
(the truth pass) -> U12 (deploy, live proof, accept, close). Each stage starts only when the
previous gate is green. A delay is reported against the stage, not converted into a new date.

## Cost

One static tree, one browser suite, one parity instrument, one public Keycloak client and one host
route on the existing image and service. No new runtime, deployment, port or database. The recurring
cost is the maintenance of two clients, bounded by the one-contract rule and the trace-parity tests.
There is no token-spend KPI (owner decision 2026-11-25); the cost side is stated in people and
surface, not in tokens.

## Approval

The three baselines were taken through `projects.baseline` and approved by a seat other than the
requester: scope, schedule and cost were approved on 2026-11-29 at 14:52Z. The approval ids are in
the live record; this document states what each baseline freezes. A re-baseline needs an approved
change request citing the current baseline (`change_id`), as the engine's `baseline_change_guard`
requires. The requester never approves its own baseline.
