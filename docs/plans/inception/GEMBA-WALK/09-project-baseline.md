---
document: GEMBA-WALK/project-baseline
version: 1
status: draft
project: GEMBA-WALK
category: project-baseline
phase: G
plateau: capability
owner: programme-manager
reviewer: SRO
review_date: 2026-12-03
---

# GEMBA-WALK — Project baseline

> The three baselines the closure reads, taken through `projects.baseline` and approved by a seat
> other than the requester. The approval ids are filled from the live read-back at the act; this
> document is the reviewed statement of what each baseline freezes.

## Scope

The route and action census frozen at `docs/evidence/walk-census.json` (56 route patterns, the
action registry), the five wings (G0, S1–S4), the retained V1 surfaces, the game-host dispatch and
boundary, the parity instrument, the completeness gate, and P7 (the nine-floor building, roles,
andon, basements, presence gated, the 3D adapter). A scope change is a change request with a
`baseline_ref`, never a silent edit.

## Schedule

Stage order and gates, not calendar dates: G0 (foundation, instrument, serving) → S1–S4 (the wings)
→ the closure chain (charter → scope baseline → registers → schedule/cost baselines → the accepted
deliverable → the close) → P7 (the building). Each stage starts only when the previous gate is green.

## Cost

One static tree, one browser suite, one instrument, one public Keycloak client and one host route on
the existing image and service, plus one 3D adapter module and its nine-floor spike. No new runtime
or service cost. **No token-spend KPI** (owner decision 2026-11-25).

## Approval

| Baseline | id | approved_by | taken_at |
|---|---|---|---|
| scope | to fill at the live act | to fill | to fill |
| schedule | to fill at the live act | to fill | to fill |
| cost | to fill at the live act | to fill | to fill |

A re-baseline needs an approved change request citing the current baseline (`change_id`), as the
engine's `baseline_change_guard` requires.
