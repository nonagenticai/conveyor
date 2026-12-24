---
document_id: "01a275a9-f383-77f8-9fd0-31784dc6e89e"
version: 1
title: "PI plan — tranche 1 (retrospective)"
project: "P0"
unit: "tranche-1"
category: "pi-plan"
published_at: "2026-12-14T17:50:15.965731+00:00"
---

# PI plan — tranche 1 (retrospective)

**Programme:** conveyor V2 · **Tranche:** 1 (`01a1e9e0-d787-7f5c-b5ed-15b05f3dc531`, authorised by
the tranche-0 `continue` review `01a1ed84-e111-7082-9fa8-7fe77ccc9024`) · **Period:** `tranche-1` ·
**Retrospective record written 2026-11-21.**

This plan is written after the tranche's delivery was recorded. Nothing is backdated: the cadence
rows, this plan and its objectives are created now and labelled retrospective.

## Objectives

The tranche-1 objectives below are assessed in the PI objectives published with this plan; each row names its objective, the project it belongs to and its planned business value (S02 8, T1 8, T11 5), with all three objectives assessed in the PI objectives published with this plan.

| # | Objective | Project | Planned BV |
|---|---|---|---:|
| 1 | The workspace runs with forced RLS, auth, a fail-closed licence gate and a fenced job runner | S02 | 8 |
| 2 | The plan spine exists as rows and recomputes | T1 | 8 |
| 3 | Metrics and metering are computed from rows, never stored opinions | T11 | 5 |

The objectives are assessed in the PI objectives published with this plan.

## Plan

The plan table records, for each of the three projects — S02, T1 and T11 — the deliverable materialised for this increment and the acceptance that decides it. S02, T1 and T11 are each recorded with their deliverable and acceptance; the dependencies recorded below are S02 ← S00; T1 ← T0, P0; T11 ← P0.

| Project | Deliverable materialised for this increment | Acceptance |
|---|---|---|
| S02 | The workspace skeleton: 11 platform tables with forced RLS, OIDC/dev auth, the licence gate, the fenced job runner and the replaying SSE stream | its acceptance manifest; stays active (issue #2 open) |
| T1 | The plan spine: WBS, baselines, the one six-kind register, dependencies, programme cadence, tranches, benefit profiles and links | its acceptance manifest |
| T11 | Metrics, metering and maturity over rows: flow, quality, cost and governance; C0–C5; roll-ups and drill-down | its acceptance manifest |

Dependencies as recorded: S02 ← S00; T1 ← T0, P0; T11 ← P0.

## WSJF order

The four typed inputs per deliverable, in the order the plan takes them. The inputs are stored on the
WBS node; the score is derived, never stored. They were assessed retrospectively from each project's
recorded scope, dependency position and risk — judgements, not measurements.

| Order | Deliverable | BV | TC | RR | Size | WSJF |
|---:|---|---:|---:|---:|---:|---:|
| 1 | T1 — plan spine | 8 | 5 | 8 | 8 | 2.63 |
| 2 | S02 — workspace skeleton | 8 | 8 | 8 | 13 | 1.85 |
| 3 | T11 — metrics, metering and maturity | 5 | 3 | 5 | 8 | 1.63 |

## Capacity and WIP

One rework lane (the `issue/526-u5a` branch), one session, three projects in this increment. The
tranche's WIP limit is the batch table in issue #526: a project enters only when its predecessor's
tranche is reviewed. No project starts before its tranche is authorised; tranche 1 was authorised by
the tranche-0 `continue` review above.

## Evidence

The evidence table names, for each deliverable — S02, T1 and T11 — the manifest, issue or tree record that proves it. Each deliverable's evidence is a manifest under `acceptance/programme/` or the recorded tree and issue state; the rows below list each deliverable against its evidence.

| Deliverable | Evidence |
|---|---|
| S02 | `acceptance/programme/S02.toml` against a fresh live snapshot; the plan's §5 deliverables in the tree |
| T1 | `acceptance/programme/T1.toml`; issue #72 closed; the spine tables and actions in the compiled registry |
| T11 | `acceptance/programme/T11.toml`; issues #84 and #458 closed; the measure read model |

## Dependencies

The dependency table records S02 ← S00; T1 ← T0, P0; T11 ← P0: S02 needs S00, T1 needs T0 and P0, and T11 needs P0. These are the recorded dependencies for the three projects of the tranche-1 increment.

| From | To | Kind |
|---|---|---|
| S02 | S00 | needs |
| T1 | T0, P0 | needs |
| T11 | P0 | needs |

## Backlog refinement

The tranche-1 refinement cadence row is recorded for period `tranche-1` beside the PI cadence row (see the tranche-1 acts page). The recorded dependencies S02 ← S00, T1 ← T0, P0 and T11 ← P0 fixed the WSJF order of this plan — T1 first at 2.63, S02 second at 1.85 and T11 third at 1.63 — and the four typed inputs per deliverable are stored on the WBS node with the score derived rather than stored.

## Links

- Cadence rows: `pi` and `refinement` for period `tranche-1` (see the tranche-1 acts page).
- Tranche: `01a1e9e0-d787-7f5c-b5ed-15b05f3dc531`.
- Issue: #526 (U5b).
