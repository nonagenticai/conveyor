---
document_id: "01a275ae-8bef-7230-95b7-347c49c9b4f0"
version: 1
title: "Project Baseline — Decision-forum governance (follow-on)"
project: "T19F"
unit: "artefact:T19F:project-baseline:0fe09981bec5021c"
category: "project-baseline"
published_at: "2026-12-14T17:57:20.510806+00:00"
---

# # Project Baseline — Decision-forum governance (follow-on)

## Scope

This project baseline is the frozen scope snapshot for the Decision-forum governance (follow-on) delivery (T19F), recorded against project `01a210ba-b6cb-76cc-82a3-a2b45cfb498f` and claimed under the unit `artefact:T19F:project-baseline:0fe09981bec5021c`. The baseline owner is **georgiedekker** (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`). The scope record (`kind: scope`, baseline ID `01a22872-7915-7078-81c6-532c8b9bcf86`) was taken at `2026-11-29T17:55:20.441335+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), carries `version: 1`, and is marked `frozen: true`. It was approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`).

The frozen snapshot binds the project's WBS deliverable and its full twelve-entry register of benefits, dependencies, assumptions, issues and risks. That register is reproduced verbatim below, including each code, identifier, status, severity and impact.

| Code | ID | Kind | Status | Severity | Impact | Title |
|---|---|---|---|---|---|---|
| T19F-B3 | 01a22872-7126-77e4-982d-6cc2f8439e00 | benefit | open | — | — | One meeting per cadence slot, without a stronger scheduling contract |
| T19F-B2 | 01a22872-69af-7ea1-bfce-7f7cd881f6d3 | benefit | open | — | — | Board decisions are bound to the forum that took them |
| T19F-B1 | 01a22872-6318-711f-88cd-6e8ba17dbf4e | benefit | open | — | — | Forum policy changes without mutating history |
| T19F-D2 | 01a22872-5c70-7583-844a-3f0122b35652 | dependency | open | — | — | T19F is the last delivery member of tranche 6 |
| T19F-D1 | 01a22872-5606-7e0a-a980-0d61e6d115cf | dependency | met | — | — | T19F depends on T19 and T17 and on the tranche-5 authority |
| T19F-A3 | 01a22872-4ff8-7e6e-b123-0185b7e597fe | assumption | held | — | — | T19's uq_meeting_live remains the slot rule |
| T19F-A2 | 01a22872-49e6-704b-b81b-d207996dc1c8 | assumption | held | — | — | The direct architecture.board_decide path stays unchanged |
| T19F-A1 | 01a22872-436d-7826-b7d0-678493c1863f | assumption | held | — | — | The 2026-11-27 rework snapshot is the authoritative record for T19F |
| T19F-I2 | 01a22872-3d40-7326-91ed-0327a149898b | issue | open | low | — | Closure is deferred to the tranche-6 review by the plan's own §10 |
| T19F-I1 | 01a22872-369f-7096-9ae5-45934db7675e | issue | open | medium | — | The record carried no lifecycle set for T19F; this pack supplies it retrospectively |
| T19F-R2 | 01a22872-3031-7394-8e59-ecd04920293a | risk | open | medium | 3 | The live gate depends on the record the transport reaches, not on a hermetic fixture |
| T19F-R1 | 01a22872-28e6-7c75-9e52-eb6e92969297 | risk | open | medium | 2 | The live gate's approval lookup does not page, so a busy record can hide the sitting's row |

The single WBS deliverable captured by this baseline is:

| ID | Kind | Title | Position | Status | Business value | Risk reduction | Time criticality | Job size |
|---|---|---|---|---|---|---|---|---|
| 01a22872-790a-7458-bb0c-cdcfa4cfff33 | deliverable | Decision-forum governance — versioned policy, bound board sittings and cadence materialisation | 1.0 | open | 9 | 10 | 6 | 14 |

The scope baseline row in the record is:

| Kind | ID | Version | Status | Taken at | Taken by | Approved by | Created at |
|---|---|---|---|---|---|---|---|
| scope | 01a22872-7915-7078-81c6-532c8b9bcf86 | 1 | frozen snapshot | 2026-11-29T17:55:20.441335+00:00 | georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 2026-11-29T17:55:20.441335+00:00 |

"

 The register contains 12 entries: 3 benefits, 2 dependencies, 3 assumptions, 2 issues and 2 risks. Their identifiers and statuses are properties of this frozen baseline and must not be altered without a new baseline version.

## Schedule

The schedule baseline (`kind: schedule`, baseline ID `01a22872-8145-7f25-80b2-0505ed64d41d`) was taken at `2026-11-29T17:55:22.537075+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), carries `version: 1`, and was approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`).

| Kind | ID | Version | Status | Taken at | Taken by | Approved by | Created at |
|---|---|---|---|---|---|---|---|
| schedule | 01a22872-8145-7f25-80b2-0505ed64d41d | 1 | frozen snapshot | 2026-11-29T17:55:22.537075+00:00 | georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 2026-11-29T17:55:22.537075+00:00 |

The schedule is expressed through the frozen WBS deliverable `01a22872-790a-7458-bb0c-cdcfa4cfff33` (“Decision-forum governance — versioned policy, bound board sittings and cadence materialisation”), which sits at `position: 1.0` with status `open`. Its schedule-weighting metrics are `business_value: 9`, `risk_reduction: 10`, `time_criticality: 6` and `job_size: 14`. Dependency entries in the register record the scheduling order: `T19F-D2` (open): T19F is the last delivery member of tranche 6, `T19F-D1` (met): T19F depends on T19 and T17 and on the tranche-5 authority. The schedule snapshot is identical to the scope and cost snapshots; all three share the same frozen register and WBS rows.

## Cost

The cost baseline (`kind: cost`, baseline ID `01a22872-8fd7-77d9-93ca-b50edc7872ca`) was taken at `2026-11-29T17:55:26.2709+00:00` by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), carries `version: 1`, and was approved by `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`).

| Kind | ID | Version | Status | Taken at | Taken by | Approved by | Created at |
|---|---|---|---|---|---|---|---|
| cost | 01a22872-8fd7-77d9-93ca-b50edc7872ca | 1 | frozen snapshot | 2026-11-29T17:55:26.2709+00:00 | georgiedekker (01a1efd4-c3e5-7b74-b32b-1b15683a8c4e) | conveyor-approver (01a1e8a7-8b23-76a9-9114-aafb95f7a545) | 2026-11-29T17:55:26.2709+00:00 |

The cost baseline is carried by the same frozen snapshot as scope and schedule: the WBS deliverable `01a22872-790a-7458-bb0c-cdcfa4cfff33` has `job_size: 14`, `business_value: 9`, `risk_reduction: 10` and `time_criticality: 6`. The record contains no monetary amount, so cost is represented only through these WBS estimates plus the risk register entries with their impact and severity: `T19F-R2` (severity medium, impact 3), `T19F-R1` (severity medium, impact 2). The open issues carried at this baseline are `T19F-I2` (severity low): Closure is deferred to the tranche-6 review by the plan's own §10, `T19F-I1` (severity medium): The record carried no lifecycle set for T19F; this pack supplies it retrospectively.

## Approval

Each of the three baselines was put through a `baseline` gate approval card of kind `pm`. All three cards are `approved` at `version: 2`, each with `required_decisions: 1`, `approver_kind: human`, and gate policy `floor: 1`, `source: default`. The cards were requested by `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`) and the baselines carry the approving identity `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`).

| Card ID | Gate | Kind | Description | Baseline ID | Status | Version | Required decisions | Requested by | Created at | Updated at |
|---|---|---|---|---|---|---|---|---|---|---|
| 01a22872-791b-73a2-b502-80fa6c1373a4 | baseline | pm | Approve the scope baseline | 01a22872-7915-7078-81c6-532c8b9bcf86 | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e (georgiedekker) | 2026-11-29T17:55:20.441335+00:00 | 2026-11-29T17:56:22.934782+00:00 |
| 01a22872-814f-7608-8187-777fb3729471 | baseline | pm | Approve the schedule baseline | 01a22872-8145-7f25-80b2-0505ed64d41d | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e (georgiedekker) | 2026-11-29T17:55:22.537075+00:00 | 2026-11-29T17:55:24.440552+00:00 |
| 01a22872-8fde-72e7-bb1a-8208ed1c99f4 | baseline | pm | Approve the cost baseline | 01a22872-8fd7-77d9-93ca-b50edc7872ca | approved | 2 | 1 | 01a1efd4-c3e5-7b74-b32b-1b15683a8c4e (georgiedekker) | 2026-11-29T17:55:26.2709+00:00 | 2026-11-29T17:55:27.863764+00:00 |

The three approvals are: `Approve the scope baseline` (card `01a22872-791b-73a2-b502-80fa6c1373a4`), `Approve the schedule baseline` (card `01a22872-814f-7608-8187-777fb3729471`), `Approve the cost baseline` (card `01a22872-8fde-72e7-bb1a-8208ed1c99f4`). The baseline owner of record is georgiedekker (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), and each card's baseline ID matches the scope, schedule or cost baseline row in the same snapshot.

## Links

The baseline record is sourced from `msp.json#/project_baselines` for the frozen snapshots and `work.json#/approvals` for the three approval cards. The project identifier is `01a210ba-b6cb-76cc-82a3-a2b45cfb498f`, the owning member is `georgiedekker` (`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`), and the delivering unit is `artefact:T19F:project-baseline:0fe09981bec5021c`. The three baseline revisions are scope `01a22872-7915-7078-81c6-532c8b9bcf86`, schedule `01a22872-8145-7f25-80b2-0505ed64d41d` and cost `01a22872-8fd7-77d9-93ca-b50edc7872ca`, all at `version: 1`; the approval cards are `01a22872-791b-73a2-b502-80fa6c1373a4`, `01a22872-814f-7608-8187-777fb3729471`, `01a22872-8fde-72e7-bb1a-8208ed1c99f4`.
