---
document: evidence/architecture-preliminary/maturity-target-plan-prepared
version: 1
status: pending
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9
rationale: prepared input for the dated architecture maturity target plan through architecture.maturity_plan (conveyor#3154 P1, MSH.1); status pending — the project id is the ARCH-PRELIM project (01a29281-ea0a-765f-8ef6-2b5f0d015b7e, P1.M1.2 maturity/skills hardening) and the assessment id is the retained baseline receipt; the Board has not decided the plan, and the live-pending recording requires the Board-gated maturity.plan call; no live invocation is recorded here.
---

# Maturity target plan — prepared input for ARCH-PRELIM (pending, live-pending)

**Status: pending (live-pending) — not recorded live; the Board decision is pending.** This file is
the prepared input for the dated target plan for the adopted nine-dimension maturity model
([`../../plans/architecture/preliminary/architecture-maturity-model.md`](../../plans/architecture/preliminary/architecture-maturity-model.md)
§3, §4, §6) and the recorded baseline receipt
(`docs/evidence/t9-live/architecture-reads-20261210T194140Z.json`, `maturity_list`). It records the
`architecture.maturity_plan` input template and the dated milestones; it records no live
`wbs_node` row, no Board approval and no adopted target score. The prepared input
resolves the project id to the **ARCH-PRELIM** project (`01a29281-ea0a-765f-8ef6-2b5f0d015b7e`,
the Preliminary foundations project whose work package P1.M1.2 hardens the maturity and skills
assessment surface; measured read-only from `docs/plans/architecture-buildout/PROGRAMME.md` §2
on 2026-12-21), and `assessment_id` names the retained baseline receipt group
(`01a1f2c2-3e8c-730f-906d-cd2baf65722a`) resolved against `maturity_list` at the live call. The
issue's live Then ("a dated target plan is recorded") is **live-pending**, not satisfied:
recording it in the tenant requires the Board-gated `architecture.maturity_plan` call. No target score is
adopted here: the baseline scores are the recorded receipt's and the milestone definitions are
the owner deck's adopted descriptions in §4 read row-by-row against the measured baseline.

| Field | Value |
|---|---|
| Action | `architecture.maturity_plan` (`POST /api/actions/architecture.maturity_plan/invocations`) |
| Input shape | project id resolved to ARCH-PRELIM `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`; `assessment_id` `01a1f2c2-3e8c-730f-906d-cd2baf65722a` (the retained baseline receipt group); Board decision pending |
| Recorded baseline | `assessment_id` `01a1f2c2-3e8c-730f-906d-cd2baf65722a`, stage `under development (baseline 2026-11-19)`, assessed 2026-11-19 (the twin retained by the ART.16 duplicate-group removal; live removal pending deployment) |
| Duplicate twin | `01a1f2ca-fdf6-7698-b685-e1e94dd454be` — measured identical in `docs/evidence/t9-live/duplicate-group-20261210T194219Z.json`; removed through `architecture.assessments_remove` (live-pending) |
| Baseline scores (recorded, not re-typed) | `architecture_process` 3, `it_security` 3, `senior_management` 3, `architecture_development` 2, `business_linkage` 2, `architecture_communication` 2, `architecture_governance` 2, `investment_strategy` 2, `operating_unit_participation` 1 |
| Milestone definitions | `architecture-maturity-model.md` §4: Baseline, Stage 1 and Stage 2, read row-by-row against the measured baseline; the prepared targets are above the recorded baseline (the deck's illustrative 2 / 1 baseline is superseded by the measured receipt) |
| Board decision | pending — the Board records a dated target score per dimension through `architecture.maturity_plan`; the assessor prepares this template and never signs it |
| Live status | **live-pending** — no dated target plan is recorded in the tenant; the Board-gated `architecture.maturity_plan` call is pending |
| Source tests | `crates/api/tests/architecture_capability.rs::a_maturity_assessment_needs_every_dimension` (the behavioural `maturity_plan` path) and `a_duplicate_maturity_group_is_removed_against_its_identical_twin` |
| Local proof | `bash scripts/ci/tests/maturity_skills_hardening.sh MSH.1` (static: committed files only; prints the live-pending line) |
| Trigger | conveyor#3154 Part P1 (MSH.1); `docs/evidence/t9-live/README.md` ART.16 |

## 1. `architecture.maturity_plan` input (prepared, not executed)

This is the **prepared input** for the live call; it is not executed and no live row is claimed.
The project id is the ARCH-PRELIM project (`01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, read-only from
`docs/plans/architecture-buildout/PROGRAMME.md` §2, the project whose P1.M1.2 work package owns
the maturity and skills assessment surface). The `assessment_id` is the retained baseline
receipt id (`01a1f2c2-3e8c-730f-906d-cd2baf65722a`) resolved against `maturity_list` at the live
call. The milestone dates are the adopted/review dates and every Stage 1 / Stage 2 target is
above the measured baseline (the recorded baseline is `architecture_process` 3, `it_security` 3,
`senior_management` 3; `architecture_development`, `business_linkage`, `architecture_communication`,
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
asserted by this file. The Board's decision records the dated target scores; the milestone
strings above express the prepared targets relative to the measured baseline and above it.

## 2. Effect of the action when the Board records it

- `architecture.maturity_plan` writes one `wbs_node(kind = 'milestone', status = 'open')` per
  milestone under the named capability project, in order, each with
  `meta.assessment_id` naming the retained baseline group, and returns the `node_ids`.
- An unknown `assessment_id` is refused `404` before any `wbs_node` is written.
- The behaviour is covered by
  `crates/api/tests/architecture_capability.rs::a_maturity_assessment_needs_every_dimension`.

## 3. Status and what is not claimed

- **Pending (live-pending).** No live `architecture.maturity_plan` invocation ran for this file;
  no `wbs_node` row and no Board approval exist; the Board decision is pending and the
  prepared input names the ARCH-PRELIM project id and the retained baseline assessment id. Recording the dated target
  plan in the tenant is live-pending and requires the Board-gated `architecture.maturity_plan`
  call; the issue's live Then is not satisfied.
- **Not a target decision.** No dimension's target score is adopted here; the dates above are
  the model's own adopted/review dates, and the Board decides the dated target scores.
- **Live removal pending deployment.** `architecture.assessments_remove` and its store check
  are in the code path with local tests, and `architect` holds the grant, but the ART.16
  duplicate group in the live tenant is removed only after the image deploys and the governed
  live act runs (`scripts/ops-live-proof.sh --claim duplicate-group` is not yet supported by the
  offline script; no live receipt is claimed).
- **Completion row (to fill on the live act).**

  | Step | Project / assessment id | Read-back | Response | Status |
  |---|---|---|---|---|
  | Prepared input resolved | `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` (ARCH-PRELIM) / `01a1f2c2-3e8c-730f-906d-cd2baf65722a` | `maturity_list` baseline group + ARCH-PRELIM project id | — | pending |
  | Duplicate group removed | — | `maturity_list` returns one baseline group | — | pending |
  | Target plan recorded | — | `wbs_node` milestone rows with `meta.assessment_id` | — | pending |
  | Board decision recorded | — | decision / approval id | — | pending |
