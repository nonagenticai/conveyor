# PI objectives - tranche-17

## Objectives

Tranche 17 (`01a29281-cf55-7e8a-82bb-903f1b6a28e5`, name `Tranche 17 - Architecture buildout`) is `authorised` (`authorised_at` `2026-12-21T20:42:25.957917Z`, `authorisation_review_id` `01a29a57-6339-7860-bf80-284235ea0fd9`) and carries 5 projects: `ARCH-BIZ`, `ARCH-DATA`, `ARCH-MODEL`, `ARCH-PRELIM` and `ARCH-PRINCIPLES`, all `active` (counted from `programme.json` `projects` filtered to the tranche id). Its recorded exit criteria are: "every project milestone is met with published evidence: Preliminary foundations complete, PF-1 v5 and citation truth published, capability catalogue and data truth live, Motivation/Strategy model core bound and traced, Phase B business layer and strategy artefacts authored, and the live ADM gate enforced; the review records continue, pause or stop".

Each objective is the recorded desired outcome of one tranche-17 project, in outcome form:

- **O1 (`ARCH-PRELIM`).** The architecture capability's Preliminary foundations are complete and evidenced: a chartered Design Board and published governance procedures, enforced contract chain and waiver PDCA cycle, hardened maturity/skills surface, published RCDA procedures with an architecture runway backlog, harness skills and runtime agent wiring, mandatory artefact metadata enforcement, and closed ADM phase coverage gaps.
- **O2 (`ARCH-PRINCIPLES`).** PF-1 v5 is the single governed principles catalogue; every citation, derivation and compliance review resolves to the AP-## vocabulary and evidence truth is enforced on the phase gate.
- **O3 (`ARCH-DATA`).** The capability catalogue is the authoritative tenant-scoped planning and reporting surface; strategy/campaign anchors are enforced, the retired duplicate table is dropped and the architecture lives in the database.
- **O4 (`ARCH-MODEL`).** The programme Motivation/Strategy model core is published, validated, traceable through benefits.trace, bound to active capabilities, campaigns, benefits and strategy sets, and surfaced through skill and console views.
- **O5 (`ARCH-BIZ`).** The Phase B business layer and adopted strategy artefacts are authored; the live ADM gate and Preliminary approval govern the programme's architecture projects; the four T9 board and contracts P1 findings are delivered by one open unit.

## Business value

All 39 tranche-17 WBS nodes record typed `business_value` 0 (sum 0; computed from `msp.json` `wbs_nodes` filtered to the 5 tranche-17 project ids), so the planned business value recorded for each objective is 0. The installed snapshot carries no `pi_objectives` row for tranche-17: `msp.json` `pi_objectives` holds 1 row (`T10-O1`, planned value 8), tied to the tranche-14 cadence `01a249e3-6a82-7eb5-842b-e5ad8fe30b63`. No figure is inferred beyond the recorded typed inputs.

## Measurement

Each objective is judged by its project's WBS milestones and work packages: 39 rows (28 `work_package`, 11 `milestone`), all `open`; per project counts are `ARCH-PRELIM` 8, `ARCH-PRINCIPLES` 5, `ARCH-DATA` 7, `ARCH-MODEL` 10, `ARCH-BIZ` 9 (computed from `msp.json` `wbs_nodes` filtered to the five project ids), and by the canonical plan `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`. No `acceptance/programme/<ARCH-KEY>.toml` manifest exists for any of the five project keys and the installed snapshot records no demo credit for any of the 39 WBS nodes (`msp.json` `demo_credits` filtered to those node ids = 0 rows). The tranche exit criteria require every project milestone met with published evidence and the review to record `continue`, `pause` or `stop`.

## Evidence

- Tranche 17 row `01a29281-cf55-7e8a-82bb-903f1b6a28e5`: state `authorised`, `authorised_at` `2026-12-21T20:42:25.957917Z`, `authorisation_review_id` `01a29a57-6339-7860-bf80-284235ea0fd9`, in `docs/design/data/msp.json`.
- Project rows (5): `ARCH-BIZ` `01a29282-a9f9-7212-8798-0311e8be4fc7`, `ARCH-DATA` `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, `ARCH-MODEL` `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, `ARCH-PRELIM` `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, `ARCH-PRINCIPLES` `01a29282-42d1-725f-b781-b520b50b6b6b`; all `active`, plan `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`.
- WBS nodes and states: `msp.json` `wbs_nodes`; 39 rows (28 `work_package`, 11 `milestone`), all `open`; 0 `demo_credits` rows and 0 `project_baselines` rows.
- No `architecture.json` contract, artefact or compliance-review row is recorded for the five project ids (each filter = 0 rows).
- No `pi-plan` or `pi-objectives` document for tranche-17 is recorded in the installed snapshot (`artefacts.json` `documents` filtered to category `pi-plan` / `pi-objectives` and unit `tranche-17` = 0 rows each). No `cadences` row with `meta.tranche_number` 17 exists (0 rows) and no `tranche_reviews` row for the tranche exists (0 rows).
- Audit issue #2890 (T10 SAFe cadence and MSP tranches); packages `pi_plan_missing:tranche-17`, `pi_objectives_missing:tranche-17`, `pi_cadence_missing:tranche-17`, `backlog_refinement_missing:tranche-17`; acceptance `acceptance/programme/T10.toml`.

## Risks

- The five ARCH projects record no `meta.depends_on` and no `project_dependencies` row touching them (0 rows); the dependency order is the one recorded in the canonical plan only.
- All 39 WBS rows are `open`; no project baseline, architecture contract or artefact is recorded for the five project ids in the installed snapshot (0 rows each).
- No `acceptance/programme/<ARCH-KEY>.toml` manifest exists for the five project keys.

## Links

- Programme project `P0` `01a1dcb8-d24b-76de-b901-56fd56e001bc`; tranche 17 `01a29281-cf55-7e8a-82bb-903f1b6a28e5`.
- Plan: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`.
- PI plan: PI Plan - tranche-17 (published 2026-12-25; recorded in `docs/evidence/rework/T10/2026-12-25-safet-tranches-15-17/journal.md`).
- Acceptance: `acceptance/programme/T10.toml`; evidence `docs/evidence/rework/T10/`.
