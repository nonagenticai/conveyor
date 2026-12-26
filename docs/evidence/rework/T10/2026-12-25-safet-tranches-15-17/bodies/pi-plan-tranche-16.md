# PI plan - tranche-16

## Objectives

Tranche 16 (`01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`) is `closed` (`review_at` `2026-12-21T20:42:25.957917Z`) and carries 1 project: `M7` (`draft`).

Its recorded exit criteria are: "M7 retires the old applications and the remaining w2v services, the drop register is signed, and live probes pass". Its recorded entry criteria are: "the tranche-15 review decides continue".

| Project | Status | Gate |
|---|---|---|
| `M7` w2v cutover and decommission | draft | the old applications are retired and the drop register is signed with live probes passing |

## Plan

The deliverable materialised for tranche-16 is the open WBS milestone row recorded for its carrying project:

| Project | WBS node | Kind | Status | Title |
|---|---|---|---|---|
| `M7` | `01a27f48-b18e-7e18-a79a-85cd23088ef4` | milestone | open | Wave E - Deferred (later) |

## WSJF order

The tranche-16 WBS row is a milestone carrying the four typed WSJF inputs recorded in the snapshot: business value 0, time criticality 0, risk reduction 0, job size 1 (computed score 0.0: (0 + 0 + 0) / 1). It is the only WBS row for the tranche (1 row, computed from `msp.json` `wbs_nodes` filtered to the M7 project id), so the order is the single recorded milestone.

## Capacity and WIP

Carrying work in progress measured in the installed snapshot: 1 project - 1 draft (`M7`), 0 active, 0 paused (counted from `programme.json` `projects` filtered to the tranche id). Open WBS rows: 1. No PI cadence row for tranche-16 is recorded in the installed snapshot (`msp.json` `cadences` filtered to `meta.tranche_number` 16 = 0 rows); the capacity statement is the measured carrying-project WIP above.

## Evidence

- Tranche 16 row `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`: state `closed`, `review_at` `2026-12-21T20:42:25.957917Z`, in `docs/design/data/msp.json`.
- Tranche review row `01a29a57-6339-7860-bf80-284235ea0fd9`: decision `continue`, reviewer `conveyor-approver`, reviewed_at `2026-12-21T20:42:25.957917Z`, document `01a29a56-7c1e-765f-a5d1-26d1741f3d59`.
- Project row: `M7` `01a27f47-3740-7b2d-84ea-b5c6a7b1fe2f`, status `draft`, plan `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`, issue #2456 (`docs/design/data/programme.json`).
- WBS node: `01a27f48-b18e-7e18-a79a-85cd23088ef4`, kind `milestone`, status `open`, title `Wave E - Deferred (later)`; 1 row (`msp.json` `wbs_nodes` filtered to the M7 project id).
- Registered packages: `pi_plan_missing:tranche-16`, `pi_objectives_missing:tranche-16`, `pi_cadence_missing:tranche-16`, `backlog_refinement_missing:tranche-16`, `retro_lesson_missing:tranche-16`; audit issue #2890; acceptance `acceptance/programme/T10.toml`; manifest `acceptance/programme/M7.toml`.

## Dependencies

- `M7` needs `M3` (Sales capability), `M4` (Marketing capability), `M5A` (Content creation), `M5B` (Content analysis) and `M5C` (Website review and redesign).
- `msp.json` `project_dependencies` records 5 open `blocks` edges into M7 from those five projects (filtered to `to_project` = `01a27f47-3740-7b2d-84ea-b5c6a7b1fe2f`: 5 rows); M7 records no outgoing dependency edge.

## Backlog refinement

No refinement cadence row for tranche-16 is recorded in the installed snapshot (`msp.json` `cadences` filtered to `meta.tranche_number` 16 = 0 rows); the tranche-16 backlog is the single open WBS milestone row listed under Plan, refined through `acceptance/programme/M7.toml` and issue #2456.

## Links

- Programme project `P0` `01a1dcb8-d24b-76de-b901-56fd56e001bc`; tranche 16 `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`.
- Tranche review document `01a29a56-7c1e-765f-a5d1-26d1741f3d59`.
- PI objectives: PI Objectives - tranche-16 (published 2026-12-25; recorded in `docs/evidence/rework/T10/2026-12-25-safet-tranches-15-17/journal.md`).
- Acceptance: `acceptance/programme/T10.toml`; evidence `docs/evidence/rework/T10/`.
