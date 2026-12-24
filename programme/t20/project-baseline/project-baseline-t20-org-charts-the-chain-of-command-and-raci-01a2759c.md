---
document_id: "01a2759c-af3f-718d-8be6-e400e16062dd"
version: 1
title: "Project baseline — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "project-baseline"
published_at: "2026-12-14T17:48:13.244173+00:00"
---

# Project baseline — T20 Org charts, the chain of command and RACI

## Scope

Frozen as version 1 at approval; until then this is the draft the review refuses or passes. Source: `docs/plans/T20/project-wbs-baseline-registers.md` §3.1.

**In scope:** the §4.7 object — seats with a parent, an authority set and a holder in the `line` and `change` chains; the six new tables (`position`, `position_authority`, `position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread`), the `message` seat-addressing columns, and the `ENABLE`/`FORCE` RLS shape from `0074`; the recursive reads `chain_of_command`, `position_queue`, `working_set`, `team_queue` as views, never tables; the resolver at `precheck`, `positions.escalate_for`, the `implementer_id` reframing; the four chart projections through `positions.chart`; the RACI surface and matrix; structured collaboration, recorded messaging, the computed work surface; the sole-holder rule and `benefits.accountable_seat`; the `apps/web` destinations and `apps/walk` Organisation routes.

**Out of scope, permanently:** `organisation_layer` stays configuration inheritance; `membership.role`, `tenant_role_scope` and `job_authority` stay the principals and defaults (no second role store); tenancy remains the isolation boundary (P11); the P0 engine decision and P6 primacy gate; the §11 not-claimed list — no new decision store, no chat, no second frontend, and RACI letters are not gates (only an `approval` row decides). A change to either list is a change request with a `baseline_ref`, never a silent edit.

## Schedule

Stage order and gates, no calendar dates: `0.1 → 1.1 (U1) → 1.2 (U2) → 1.3 (U3) → 1.4 (U4) → 1.5 (U7) → 1.6 (U5) → 1.7 (U6) → 2.1 closure → 2.2 project close`. Each unit started only when its dependencies were merged and its plan §9 gate was green. U7 followed U4 and preceded U5; U5 consumed U1–U4 and U7; U6 closed the unit sequence.

## Cost

The existing image, service, database and migration runner; migrations `0119`, `0121`, `0122` under the existing forward-only runner. No new runtime, service, queue, store, dependency or frontend. Test cost is the existing Rust suites plus the new Playwright specs. No token-spend KPI (owner decision 2026-11-25).

## Approval

| Baseline | id | approved_by | taken_at |
|---|---|---|---|
| WBS | to record at the live act | to record | to record |
| scope | to record | to record | to record |
| schedule | to record | to record | to record |
| cost | to record | to record | to record |

No `project_baseline` row for project `01a249bc-6380-7de8-bf09-8367397aa880` appears in `/tmp/u3-live/data/msp.json`; the recorded live WBS work package `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` is `open` with each acceptance criterion `met: false`. Determination: the baseline is draft version 1; no baseline id or approval is claimed. A re-baseline needs an approved change request citing the current baseline (`change_id`), as the engine's `baseline_change_guard` requires; a refused baseline write (`human_only_gate`, 409) is a gate decision recorded against the current baseline, never worked around.

The WBS, scope, schedule and cost baselines are recorded as one set in `docs/plans/T20/project-wbs-baseline-registers.md` §3; the live act that freezes them (`projects.baseline`) has not been observed. The scope in/out lists are the authority for every unit's boundary; a unit that needs surface outside them stops and raises a change request rather than extending the baseline silently.
