---
document: evidence/architecture-preliminary/maturity-target-plan-prepared
version: 1
status: pending
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9
rationale: prepared input for the dated architecture maturity target plan through architecture.maturity_plan (conveyor#3154 P1, MSH.1); status pending — the Board has not decided the plan and no live invocation is recorded here.
---

# Maturity target plan — prepared input (pending)

**Status: pending — not recorded live; the Board decision is pending.** This file prepares the
dated target plan for the adopted nine-dimension maturity model
([`../../plans/architecture/preliminary/architecture-maturity-model.md`](../../plans/architecture/preliminary/architecture-maturity-model.md)
§3, §4, §6) and the recorded baseline receipt
(`docs/evidence/t9-live/architecture-reads-20261210T194140Z.json`, `maturity_list`). It records
the exact `architecture.maturity_plan` input and the dated milestones; it records no live
`wbs_node` row, no Board approval and no target score. No target score is invented below: the
baseline scores are the recorded receipt's and the milestone definitions are the owner deck's
adopted descriptions in §4.

| Field | Value |
|---|---|
| Action | `architecture.maturity_plan` (`POST /api/actions/architecture.maturity_plan/invocations`) |
| Recorded baseline | `assessment_id` `01a1f2c2-3e8c-730f-906d-cd2baf65722a`, stage `under development (baseline 2026-11-19)`, assessed 2026-11-19 (the twin retained by the ART.16 duplicate-group removal; live removal pending deployment) |
| Duplicate twin | `01a1f2ca-fdf6-7698-b685-e1e94dd454be` — measured identical in `docs/evidence/t9-live/duplicate-group-20261210T194219Z.json`; removed through `architecture.assessments_remove` |
| Baseline scores (recorded, not re-typed) | `architecture_process` 3, `it_security` 3, `senior_management` 3, `architecture_development` 2, `business_linkage` 2, `architecture_communication` 2, `architecture_governance` 2, `investment_strategy` 2, `operating_unit_participation` 1 |
| Milestone definitions | `architecture-maturity-model.md` §4: Baseline, Stage 1 (`Architecture process 2 → 3 → 4; the other eight dimensions 1 → 2 → 3`) and Stage 2 |
| Board decision | pending — the Board records a dated target score per dimension through `architecture.maturity_plan`; the assessor prepares this input and never signs it |
| Source tests | `crates/api/tests/architecture_capability.rs::a_maturity_assessment_needs_every_dimension` (the behavioural `maturity_plan` path) and `a_duplicate_maturity_group_is_removed_against_its_identical_twin` |
| Local proof | `bash scripts/ci/tests/maturity_skills_hardening.sh MSH.1` (static: committed files only) |
| Trigger | conveyor#3154 Part P1 (MSH.1); `docs/evidence/t9-live/README.md` ART.16 |

## 1. Exact `architecture.maturity_plan` input (prepared, not executed)

The project id is the capability project the Board opens for the maturity plan; it is a
placeholder here until the governed live call resolves a real project id in the tenant.

```json
{
  "project_id": "PROJECT_ID_TO_RESOLVE_AT_LIVE_CALL",
  "assessment_id": "01a1f2c2-3e8c-730f-906d-cd2baf65722a",
  "milestones": [
    "2026-11-19 — Baseline recorded: nine dimensions scored in the receipt architecture-reads-20261210T194140Z.json (stage under development (baseline 2026-11-19))",
    "2026-12-19 — Baseline adopted: the owner adopted the nine-dimension model and the Stage 1 / Stage 2 milestone definitions (Table B #2)",
    "2027-01-15 — Stage 1 target reviewed (Board decision pending): architecture_process 2 → 3 and the other eight dimensions 1 → 2 per the adopted §4 milestone definitions, read row-by-row against the measured baseline",
    "2027-01-15 — Stage 2 target reviewed (Board decision pending): architecture_process 3 → 4 and the other eight dimensions 2 → 3 per the adopted §4 milestone definitions"
  ]
}
```

The dates are the three dates the adopted model and its recorded baseline already carry
(assessed 2026-11-19, adopted 2026-12-19, `review_date` 2027-01-15); no new target date or
target score is asserted by this file. The Board's decision records the dated targets.

## 2. Effect of the action when the Board records it

- `architecture.maturity_plan` writes one `wbs_node(kind = 'milestone', status = 'open')` per
  milestone under the named capability project, in order, each with
  `meta.assessment_id` naming the retained baseline group, and returns the `node_ids`.
- An unknown `assessment_id` is refused `404` before any `wbs_node` is written.
- The behaviour is covered by
  `crates/api/tests/architecture_capability.rs::a_maturity_assessment_needs_every_dimension`.

## 3. Status and what is not claimed

- **Pending.** No live `architecture.maturity_plan` invocation ran for this file; no
  `wbs_node` row and no Board approval exist; the capability project id is unresolved.
- **Not a target decision.** No dimension's target score is adopted here; the dates above are
  the model's own adopted/review dates, and the Board decides the dated target scores.
- **Live removal pending deployment.** `architecture.assessments_remove` and its store check
  are in the code path with local tests, but the ART.16 duplicate group in the live tenant is
  removed only after the image deploys and the governed live act runs
  (`scripts/ops-live-proof.sh --claim duplicate-group` is not yet supported by the offline
  script; no live receipt is claimed).
- **Completion row (to fill on the live act).**

  | Step | Project / assessment id | Read-back | Response | Status |
  |---|---|---|---|---|
  | Duplicate group removed | — | `maturity_list` returns one baseline group | — | pending |
  | Target plan recorded | — | `wbs_node` milestone rows with `meta.assessment_id` | — | pending |
  | Board decision recorded | — | decision / approval id | — | pending |
