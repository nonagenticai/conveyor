---
document_id: "01a2757e-1756-7709-9c40-82dad9596191"
version: 1
title: "Project Brief — T1 (retrospective, 2026-11-21)"
project: "T1"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:04:28.522367+00:00"
---

# Project brief — T1 Plan spine (retrospective, 2026-11-21)

## Outcome

The conveyor has a plan spine: a baseline that does not move, a change request with an impact block, a refused self-approval, WSJF recomputed from four typed inputs, an in-flight portfolio read, an acyclic dependency graph, and MSP rows that make a benefit a measurement record and a tranche review evidence-bearing.

## Boundary

T1 owns the rows, actions and refusals. The decision ladder is T2, the PM job is T3, cadence materialisation and PI planning and the benefits-realization procedure are T10, metrics are T11. V1's `outline` tree is untouched and not backfilled. The Portfolio page's WSJF-backlog, cadence and capacity tabs remain fixtures; only `portfolio.in_flight` becomes live.

## Reuse sources

`migrations/0002_domain.sql` (programme, project, approval, approval_decision); `crates/actions/src/control/approvals.rs` (the one gate primitive, `required_decisions`, the `(approval_id, approver_id)` index); `crates/actions/src/programme.rs` (`assert_dependencies_met` and the `meta.depends_on` fallback); `crates/actions/src/board/projects.rs`; and the repository's real-Postgres action/API test harness.

## Inception units

The published inception analysis `01a1e683-1569-7742-bfcb-4c8ed08c0e51` and architecture design `01a1e683-33ff-75ab-ba17-a7d75400afc6`, both published 2026-11-16 from main@cc88052. The design records decisions D-T1-1 to D-T1-11 and the ten scenarios P1.1–P5.3.

## Dependencies

- blocked-by: T0 and P0 (`project.meta.depends_on = ["T0", "P0"]`). The 2026-11-16 inception analysis also records issue #46 and P0 as blockers at inception.
- blocks: T2 → T3 and T9/T10 per SPEC_V2 §12's dependency line (T0 → T1 → T2 → T3; T9/T10 after T1/T3).
- related: S02 and T11 are the other projects named in the tranche-1 exit criteria.

## Acceptance

The SPEC_V2 §12 gate: one project with a baseline, a change request and a refused self-approval; WSJF recomputes from inputs; the portfolio view lists the in-flight set; a dependency cycle is refused; a benefit profile without baseline, target, method or owner is refused; a benefit-map edge names its five levels. Each clause has a named test; the rework's acceptance instrument is `acceptance/programme/T1.toml`.

## Capabilities

Baseline and change control; dual control on every gate; WSJF prioritisation; the in-flight portfolio; the dependency graph and cycle refusal; programme-definition rows (tranches, cadences, stakeholder profiles, programme baselines); the benefit measurement record and five-level map; the evidence-bearing tranche review.

## Plan

Held to `docs/SPEC_V2.md` §12. The project row's plan pointer is `docs/SPEC_V2.md#12` with `plan_status: draft`; no separate plan document exists. Delivered 2026-11-17 by commit `e3d7c4eb` (#72, #250); reworked retrospectively 2026-11-21.
