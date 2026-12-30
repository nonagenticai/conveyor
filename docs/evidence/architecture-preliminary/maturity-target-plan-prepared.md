---
document: evidence/architecture-preliminary/maturity-target-plan-prepared
version: 2
status: executed-live
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9
rationale: recorded live 2026-12-29 through architecture.maturity_plan (conveyor#3154 P1, MSH.1) on the ARCH-PRELIM project (01a29281-ea0a-765f-8ef6-2b5f0d015b7e) against the retained baseline assessment (01a1f2c2-3e8c-730f-906d-cd2baf65722a), four milestone wbs_node ids; the duplicate twin 01a1f2ca-fdf6-7698-b685-e1e94dd454be was removed under approval 01a2c1cc-f73b-7d38-b9e5-a58c51cb812c; live read-back 2026-12-29; the dated target scores remain a Board decision.
---

# Maturity target plan — recorded live for ARCH-PRELIM (executed-live 2026-12-29)

**Status: executed-live — recorded and read back on 2026-12-29.** This file is the record of the
dated target plan for the adopted nine-dimension maturity model
([`../../plans/architecture/preliminary/architecture-maturity-model.md`](../../plans/architecture/preliminary/architecture-maturity-model.md)
§3, §4, §6) and the recorded baseline receipt
(`docs/evidence/t9-live/architecture-reads-20261210T194140Z.json`, `maturity_list`). On
2026-12-29 the plan was recorded on the live record (live build `5271e6eaa0`) through
`architecture.maturity_plan`: project **ARCH-PRELIM** `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`
(the Preliminary foundations project whose work package P1.M1.2 hardens the maturity and skills
assessment surface), `assessment_id` `01a1f2c2-3e8c-730f-906d-cd2baf65722a` (the retained
baseline receipt group), four dated milestones returning four `wbs_node` ids
(`01a2c1cd-5fb1-79f6-8e1d-254358b42f0e`, `01a2c1cd-5fcc-7ffe-926d-357548aef7ad`,
`01a2c1cd-5fe7-7880-8172-631a6b7ce4d1`, `01a2c1cd-6001-7097-9c36-1768b4e61e17`). The live-act
records are under
`docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/3154/`.

**Historical preparation (dated fact, 2026-12-21).** This file was prepared as a pending input —
status pending, live-pending, not recorded live — before the act; the preparation wrote no live
`wbs_node` row and claimed no Board approval. The plan was recorded on 2026-12-29; the dated
target scores remain a Board decision.

| Field | Value |
|---|---|
| Action | `architecture.maturity_plan` (`POST /api/actions/architecture.maturity_plan/invocations`) — executed 2026-12-29 |
| Input shape | project id resolved to ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`; `assessment_id` `01a1f2c2-3e8c-730f-906d-cd2baf65722a` (the retained baseline receipt group) |
| Recorded baseline | `assessment_id` `01a1f2c2-3e8c-730f-906d-cd2baf65722a`, stage `under development (baseline 2026-11-19)`, assessed 2026-11-19 |
| Duplicate twin | `01a1f2ca-fdf6-7698-b685-e1e94dd454be` — measured identical in `docs/evidence/t9-live/duplicate-group-20261210T194219Z.json`; removed 2026-12-29 through `architecture.assessments_remove` under approval `01a2c1cc-f73b-7d38-b9e5-a58c51cb812c` (retained `01a1f2c2-3e8c-730f-906d-cd2baf65722a`) |
| Baseline scores (recorded, not re-typed) | `architecture_process` 3, `it_security` 3, `senior_management` 3, `architecture_development` 2, `business_linkage` 2, `architecture_communication` 2, `architecture_governance` 2, `investment_strategy` 2, `operating_unit_participation` 1 |
| Milestone definitions | `architecture-maturity-model.md` §4: Baseline, Stage 1 and Stage 2, read row-by-row against the measured baseline; the prepared targets are above the recorded baseline (the deck's illustrative 2 / 1 baseline is superseded by the measured receipt) |
| Recorded plan milestones | four `wbs_node` rows (kind `milestone`, status `open`, positions 0–3, `meta.assessment_id` `01a1f2c2-3e8c-730f-906d-cd2baf65722a`): `01a2c1cd-5fb1-79f6-8e1d-254358b42f0e` (2026-11-19), `01a2c1cd-5fcc-7ffe-926d-357548aef7ad` (2026-12-19), `01a2c1cd-5fe7-7880-8172-631a6b7ce4d1` (2027-01-15, Stage 1), `01a2c1cd-6001-7097-9c36-1768b4e61e17` (2027-01-15, Stage 2) |
| Board decision | pending for the dated target scores — the recorded Stage 1 / Stage 2 milestone strings carry "Board decision pending"; the Board records a dated target score per dimension through `architecture.maturity_plan`; the assessor prepares this template and never signs it |
| Live status | **executed-live (live read-back 2026-12-29)** — the dated target plan is recorded in the tenant (four milestone `wbs_node` rows on ARCH-PRELIM) |
| Source tests | `crates/api/tests/architecture_capability.rs::a_maturity_assessment_needs_every_dimension` (the behavioural `maturity_plan` path) and `a_duplicate_maturity_group_is_removed_against_its_identical_twin` |
| Local proof | `bash scripts/ci/tests/maturity_skills_hardening.sh MSH.1` (static: committed files only) |
| Trigger | conveyor#3154 Part P1 (MSH.1); `docs/evidence/t9-live/README.md` ART.16 |

## 1. The executed `architecture.maturity_plan` input (recorded 2026-12-29)

This is the input executed on 2026-12-29; it returned the four `node_ids` above. The project id
is the ARCH-PRELIM project (`01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, the project whose P1.M1.2
work package owns the maturity and skills assessment surface). The `assessment_id` is the
retained baseline receipt id (`01a1f2c2-3e8c-730f-906d-cd2baf65722a`). The milestone dates are
the adopted/review dates and every Stage 1 / Stage 2 target is above the measured baseline (the
recorded baseline is `architecture_process` 3, `it_security` 3, `senior_management` 3;
`architecture_development`, `business_linkage`, `architecture_communication`,
`architecture_governance`, `investment_strategy` 2; `operating_unit_participation` 1).

```json
{
  "project_id": "01a29281-ea0a-765f-8ef6-2b5f0d015b7e",
  "assessment_id": "01a1f2c2-3e8c-730f-906d-cd2baf65722a",
  "milestones": [
    "2026-11-19 — Baseline recorded: nine dimensions scored in the receipt architecture-reads-20261210T194140Z.json (stage under development (baseline 2026-11-19)): architecture_process 3, it_security 3, senior_management 3, architecture_development 2, business_linkage 2, architecture_communication 2, architecture_governance 2, investment_strategy 2, operating_unit_participation 1",
    "2026-12-19 — Baseline adopted: the owner adopted the nine-dimension model and the Stage 1 / Stage 2 milestone definitions (Table B #2)",
    "2027-01-15 — Stage 1 target reviewed (Board decision pending; every target above the recorded baseline): architecture_process 3 → 4, it_security 3 → 4, senior_management 3 → 4, architecture_development 2 → 3, business_linkage 2 → 3, architecture_communication 2 → 3, architecture_governance 2 → 3, investment_strategy 2 → 3, operating_unit_participation 1 → 2, read row-by-row against the measured baseline receipt",
    "2027-01-15 — Stage 2 target reviewed (Board decision pending; every target above the recorded baseline): architecture_process 4 → 5, it_security 4 → 5, senior_management 4 → 5, architecture_development 3 → 4, business_linkage 3 → 4, architecture_communication 3 → 4, architecture_governance 3 → 4, investment_strategy 3 → 4, operating_unit_participation 2 → 3"
  ]
}
```

The dates are the three dates the adopted model and its recorded baseline already carry
(assessed 2026-11-19, adopted 2026-12-19, `review_date` 2027-01-15); no new target date is
asserted by this file. The Board's decision records the dated target scores; the recorded
milestone strings express the targets relative to the measured baseline and above it, and mark
the Stage 1 / Stage 2 reviews "Board decision pending".

## 2. Effect of the action (recorded)

- `architecture.maturity_plan` wrote one `wbs_node(kind = 'milestone', status = 'open')` per
  milestone under the ARCH-PRELIM project, in order, each with `meta.assessment_id` naming the
  retained baseline group, and returned the four `node_ids` listed in the table above.
- An unknown `assessment_id` is refused `404` before any `wbs_node` is written.
- The behaviour is covered by
  `crates/api/tests/architecture_capability.rs::a_maturity_assessment_needs_every_dimension`.

## 3. Status and what is claimed / not claimed

- **Recorded live (read-back 2026-12-29).** The dated target plan is recorded in the tenant
  through `architecture.maturity_plan` on ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`
  against the retained baseline `01a1f2c2-3e8c-730f-906d-cd2baf65722a`: four milestone
  `wbs_node` rows `01a2c1cd-5fb1-79f6-8e1d-254358b42f0e`,
  `01a2c1cd-5fcc-7ffe-926d-357548aef7ad`, `01a2c1cd-5fe7-7880-8172-631a6b7ce4d1`,
  `01a2c1cd-6001-7097-9c36-1768b4e61e17`.
- **Not a target decision.** No target score is adopted here; the dates above are the model's
  own adopted/review dates, and the Board decides the dated target scores.
- **Duplicate removed live.** `architecture.assessments_remove` removed the ART.16 duplicate
  group `01a1f2ca-fdf6-7698-b685-e1e94dd454be` under approval
  `01a2c1cc-f73b-7d38-b9e5-a58c51cb812c`, retaining `01a1f2c2-3e8c-730f-906d-cd2baf65722a`;
  the read-back shows nine `architecture_maturity` rows in one group.
- **Completion record.**

  | Step | Project / assessment id | Read-back | Response | Status |
  |---|---|---|---|---|
  | Input resolved | `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` (ARCH-PRELIM) / `01a1f2c2-3e8c-730f-906d-cd2baf65722a` | `maturity_list` baseline group + ARCH-PRELIM project id | — | recorded |
  | Duplicate group removed | removed `01a1f2ca-fdf6-7698-b685-e1e94dd454be`, retained `01a1f2c2-3e8c-730f-906d-cd2baf65722a` | `maturity_list` returns one baseline group (9 rows) | `{"removed": "01a1f2ca-fdf6-7698-b685-e1e94dd454be", "retained": "01a1f2c2-3e8c-730f-906d-cd2baf65722a"}` | removed 2026-12-29 (approval `01a2c1cc-f73b-7d38-b9e5-a58c51cb812c`) |
  | Target plan recorded | ARCH-PRELIM / `01a1f2c2-3e8c-730f-906d-cd2baf65722a` | `wbs_node` milestone rows with `meta.assessment_id` | `node_ids` = four ids above | recorded 2026-12-29 |
  | Board decision (dated target scores) | — | — | — | pending — the dated target scores remain a Board decision |
