---
document_id: "01a2759c-b890-75b4-904d-a56d46a42b87"
version: 1
title: "Project WBS — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "project-wbs"
published_at: "2026-12-14T17:48:16.042059+00:00"
---

# Project WBS — T20 Org charts, the chain of command and RACI

## Work packages

From `docs/plans/T20/project-wbs-baseline-registers.md` §2. One unit node = one issue = one branch = one PR.

| WBS | Node | Content | State |
|---|---|---|---|
| 0.1 | Project registration | Live `development_projects` row and the T20 pack (brief, inception, architecture, typed artefacts, SoAW, delivery contract, compliance review, WBS/baseline/registers, BDD pack) | Row measured live; pack draft v1; live artefact ids, contracts and approvals to record |
| 1.1 | U1 positions data model | `0119`: `position`, `position_authority`, `position_delegation`; line and change chains; `chain_of_command` | Delivered #1130 |
| 1.2 | U2 resolver and escalation | Resolution step at `precheck` (position → `job_authority` → `Scope::granted_to` → refuse); `positions.escalate_for`; `implementer_id` reframed | Delivered #1136 |
| 1.3 | U3 RACI | `0121`: `raci_assignment`, partial unique `A` index; `raci.matrix` | Delivered #1141 |
| 1.4 | U4 collaboration and queues | `0122`: `collaboration_request`, `message_thread`, `message` seat columns; `queues.position\|working_set\|team` | Delivered #1169 (PR #1294) |
| 1.5 | U7 sole holder and accountable seat | Sole-holder rule; `benefits.accountable_seat` via RACI `A` or change-chain `approve` | Delivered #1194 (PR #1309) |
| 1.6 | U5 UI destinations | `/organisation/chart`, `/organisation/raci`, `/organisation/positions/:id`; walk Organisation routes | Delivered #1182 (PR #1323) |
| 1.7 | U6 registration and acceptance | `seed/programme.json` T20 row; SPEC_V2 §12 determination; acceptance re-run | Delivered #1183 (PR #1353) |
| 2.1 | Closure review | T20-A17 closure review and T20-A1 evidence read against the delivery contract | To record |
| 2.2 | Project close | #302 close gate and T10 tranche-review receipt | To record |

No node starts before its dependencies are merged. A unit that cannot meet its acceptance stops and raises a change request; it does not redefine acceptance.

## Acceptance

The acceptance column is the plan §8 text; the plan §9 gate applies per unit: U1's migration applied forward-only on real Postgres; U2's refusal proved through HTTP, not a unit call; U3's three refusals as three separate scenarios; U4 proves a note cannot move a card; U5 proved with Playwright asserting empty, error, happy and one refusal; U6 records T12's re-run in the tranche review.

Unit-level refusals: U1 `422 position_scope_violation`, `422 position_cycle`, `409 position_vacant`; U2 `409 authority_escalation_denied`, `409 no_authority_in_chain`; U3 `409 accountable_exists`, `422 responsible_required`, `422 dual_control_same_holder`; U4 `409 position_vacant` and a refused consultation without a `C` row; U5 the four states per destination; U7 the sole-holder success plus `422 dual_control_same_holder`, `409 position_vacant`, `409 no_authority_in_chain`.

## Status

All seven build units are merged on `origin/main` (U1 #1130/PR #1133/`83651b379`; U2 #1136/PR #1164/`793e7c9e4`; U3 #1141/PR #1150/`20262412a`; U4 #1169/PR #1294/`04bb6f531`; U5 #1182/PR #1323/`577580027`; U6 #1183/PR #1353/`c9f052929`; U7 #1194/PR #1309/`86adde91b`). Migration ledger rows 119, 121, 122 are recorded; live-Postgres application and all per-unit pass results are **to record**.

The live record carries one T20 `wbs_node`: `01a26f28-ed8e-7c0e-a1d3-5f958eeecd58`, title "Deliver T20's org charts, chain of command and RACI", kind `work_package`, status `open`, with three acceptance criteria all `met: false` (charts published; chain resolves every role to one reporting line; RACI assigns R/A/C/I). Closure nodes 2.1 and 2.2 are **to record**; the baseline is draft v1.
