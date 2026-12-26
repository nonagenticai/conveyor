# PI objectives - tranche-16

## Objectives

Tranche 16 (`01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`) is `closed` (`review_at` `2026-12-21T20:42:25.957917Z`) and carries 1 project: `M7` (`draft`; counted from `programme.json` `projects` filtered to the tranche id). Its recorded exit criteria are: "M7 retires the old applications and the remaining w2v services, the drop register is signed, and live probes pass".

The objectives, in outcome form, are the recorded components of that exit criteria and the M7 gate:

- **O1 (`M7`).** The old applications and the remaining w2v services are retired.
- **O2 (`M7`).** The drop register is signed.
- **O3 (`M7`).** Live probes pass.

The recorded M7 gate is: "the old applications are retired and the drop register is signed with live probes passing".

## Business value

The single tranche-16 WBS node records typed `business_value` 0 (sum 0 over 1 WBS row, computed from `msp.json` `wbs_nodes` filtered to the M7 project id), so the planned business value recorded for each objective is 0. The installed snapshot carries no `pi_objectives` row for tranche-16: `msp.json` `pi_objectives` holds 1 row (`T10-O1`, planned value 8), tied to the tranche-14 cadence `01a249e3-6a82-7eb5-842b-e5ad8fe30b63`. No figure is inferred beyond the recorded typed inputs.

## Measurement

Each objective is judged by the M7 gate and the tranche exit criteria; `acceptance/programme/M7.toml` exists. The installed snapshot records no demo credit for the single tranche-16 WBS node (`msp.json` `demo_credits` filtered to the node id = 0 rows), and the single WBS row is kind `milestone`, status `open` (no accepted deliverable). The tranche review `01a29a57-6339-7860-bf80-284235ea0fd9` records decision `continue` on `2026-12-21T20:42:25.957917Z` with document `01a29a56-7c1e-765f-a5d1-26d1741f3d59`.

## Evidence

- Tranche 16 row `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`: state `closed`, `review_at` `2026-12-21T20:42:25.957917Z`, in `docs/design/data/msp.json`.
- Tranche review row `01a29a57-6339-7860-bf80-284235ea0fd9`: decision `continue`, reviewer `conveyor-approver`, reviewed_at `2026-12-21T20:42:25.957917Z`, document `01a29a56-7c1e-765f-a5d1-26d1741f3d59`.
- Project row (1): `M7` `01a27f47-3740-7b2d-84ea-b5c6a7b1fe2f`, status `draft`, plan `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`, issue #2456 (`docs/design/data/programme.json`).
- WBS nodes and states: `msp.json` `wbs_nodes`; 1 row (`01a27f48-b18e-7e18-a79a-85cd23088ef4`, kind `milestone`, status `open`, title `Wave E - Deferred (later)`), filtered to the M7 project id; 0 `demo_credits` rows, 0 `project_baselines` rows.
- No `pi-plan` or `pi-objectives` document for tranche-16 is recorded in the installed snapshot (`artefacts.json` `documents` filtered to category `pi-plan` / `pi-objectives` and unit `tranche-16` = 0 rows each). The single `tranche_reviews` row for the tranche is the review row above (1 row); no `cadences` row with `meta.tranche_number` 16 exists (0 rows).
- Audit issue #2890 (T10 SAFe cadence and MSP tranches); packages `pi_plan_missing:tranche-16`, `pi_objectives_missing:tranche-16`, `pi_cadence_missing:tranche-16`, `backlog_refinement_missing:tranche-16`, `retro_lesson_missing:tranche-16`; acceptance `acceptance/programme/T10.toml`.

## Risks

- `M7` is `draft` and its five dependency edges from `M3`, `M4`, `M5A`, `M5B` and `M5C` are `open` (5 rows in `msp.json` `project_dependencies` filtered to `to_project` = M7).
- The single WBS milestone is titled `Wave E - Deferred (later)` and is `open`; no project baseline is recorded for M7 in the installed snapshot.
- The tranche is `closed` while `M7` is `draft` (both recorded in the installed snapshot).

## Links

- Programme project `P0` `01a1dcb8-d24b-76de-b901-56fd56e001bc`; tranche 16 `01a249bc-72eb-7056-b6d7-b7f0cfcdfbe6`.
- Tranche review document `01a29a56-7c1e-765f-a5d1-26d1741f3d59`.
- PI plan: PI Plan - tranche-16 (published 2026-12-25; recorded in `docs/evidence/rework/T10/2026-12-25-safet-tranches-15-17/journal.md`).
- Acceptance: `acceptance/programme/T10.toml`; evidence `docs/evidence/rework/T10/`.
