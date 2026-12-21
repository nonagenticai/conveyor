---
document: evidence/architecture-preliminary/t9-phase-gate/maturity-baseline-plan-repair-prepared
version: 1
status: prepared
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3137
rationale: prepared live repair for the duplicated maturity baseline and the dated maturity plan (conveyor#3137 P2, ADMP2.3); status prepared, live-pending; the duplicate group removal, the nine-dimension baseline and the milestone plan are Board/owner acts through the governed actions — nothing is written live here and no target score is invented.
---

# Maturity baseline and plan — prepared live repair (ADMP2.3, prepared — live-pending)

**Status: prepared — live-pending. This record writes nothing.** The duplicate removal,
the one dated nine-dimension baseline and the plan milestones are recorded through the governed
actions by the owner/Board (the destructive removal carries its approval gate). No live
`wbs_node`, waiver or target score is claimed by this delivery.

## 1. Measured live baseline (origin/design-pack-data@289b12db, 2026-11-19)

| assessment_id | stage | assessed_at | rows | scores |
|---|---|---|---|---|
| `01a1f2c2-3e8c-730f-906d-cd2baf65722a` | `under development (baseline 2026-11-19)` | 2026-11-19 | 9 | 3,3,3,2,2,2,2,2,1 |
| `01a1f2ca-fdf6-7698-b685-e1e94dd454be` | `under development (baseline 2026-11-19)` | 2026-11-19 | 9 | identical twin |

The two groups share stage, all nine dimension scores and date: they are duplicates rather than
distinguishable baselines (measured in `docs/evidence/t9-live/duplicate-group-20261210T194219Z.json`).
The snapshot reports each assessment's `assessment_id`, `stage`, `assessed_at` and `evidence`;
the retained baseline is the one dated nine-dimension assessment.

## 2. What the code now enforces

- `architecture.maturity_plan` (`plan_maturity_tx`) writes `wbs_node(kind='milestone')` rows
  carrying `meta.assessment_id`, and when an assessment is named it must carry all nine
  `MATURITY_DIMENSIONS` (`AssessmentIncomplete` otherwise; unknown 404).
- The snapshot reports the plan milestones (`architecture.maturity_plan`), and the maturity rows
  carry `assessment_id`, `stage`, `assessed_at` and `evidence` so duplicates are distinguishable
  by stage and evidence.
- `architecture.assessments_remove` removes a duplicate group only against an identical twin
  (destructive, approval-gated).
- `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.3` checks this source and the tests statically;
  the Rust tests are compile/runtime-pending (no local cargo compile).

## 3. Prepared live repair (owner/Board — NOT executed)

1. **Remove the duplicate twin** through `architecture.assessments_remove` (destructive; approved
   gate required; retained twin `01a1f2c2-3e8c-730f-906d-cd2baf65722a`):

```json
{
  "assessment_id": "01a1f2ca-fdf6-7698-b685-e1e94dd454be",
  "reason": "ART.16 duplicate of the retained baseline 01a1f2c2-3e8c-730f-906d-cd2baf65722a"
}
```

If removal is not desired, the two groups must instead be distinguished by stage and evidence:
record a distinct stage and non-empty evidence per group through `architecture.maturity_assess`
(a new assessment id), keeping one dated nine-dimension baseline as the reference.

2. **Record the dated plan** through `architecture.maturity_plan` against the retained baseline
   and the capability project (template pending the real project/assessment ids; see
   `docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md`):

```json
{
  "project_id": "<project-id>",
  "assessment_id": "01a1f2c2-3e8c-730f-906d-cd2baf65722a",
  "milestones": [
    "2026-11-19 — Baseline recorded: nine dimensions scored (stage under development (baseline 2026-11-19))",
    "2026-12-19 — Baseline adopted: the owner adopted the nine-dimension model and the Stage 1 / Stage 2 milestones",
    "2027-01-15 — Stage 1 target reviewed (Board decision pending)"
  ]
}
```

The Board records the dated target scores; this file adopts none.

## 4. What this does not claim (live-pending)

- **No live removal or plan.** No `architecture.assessments_remove` and no
  `architecture.maturity_plan` call was invoked by this delivery; both rows above are prepared
  inputs.
- **No invented target score.** The dates are the model's adopted/review dates; the Board
  decides the target scores.
- **Runtime tests pending.** The Rust tests covering ADMP2.3 are compile/runtime-pending at
  preflight; `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.3` verifies committed source/tests and
  this prepared record only.
