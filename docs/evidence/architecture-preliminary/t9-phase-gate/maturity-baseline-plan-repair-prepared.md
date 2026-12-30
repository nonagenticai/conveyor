---
document: evidence/architecture-preliminary/t9-phase-gate/maturity-baseline-plan-repair-prepared
version: 2
status: executed-live
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_issue: 3137
rationale: live repair executed 2026-12-29 for conveyor#3137 P2, ADMP2.3 — the duplicate maturity assessment 01a1f2ca-fdf6-7698-b685-e1e94dd454be was removed under approval 01a2c1cc-f73b-7d38-b9e5-a58c51cb812c through architecture.assessments_remove (retained baseline 01a1f2c2-3e8c-730f-906d-cd2baf65722a), and the dated maturity plan was recorded through architecture.maturity_plan on ARCH-PRELIM 01a29281-ea0a-765f-8ef6-2b5f0d015b7e with four milestone wbs_node rows; live read-back 2026-12-29; no target score is invented.
---

# Maturity baseline and plan — executed live repair (ADMP2.3, executed-live 2026-12-29)

**Status: executed-live — executed and read back on 2026-12-29.** On the live record (live build
`5271e6eaa0`) the duplicate maturity assessment group `01a1f2ca-fdf6-7698-b685-e1e94dd454be`
was removed through `architecture.assessments_remove` under approval
`01a2c1cc-f73b-7d38-b9e5-a58c51cb812c`, retaining the nine-dimension baseline
`01a1f2c2-3e8c-730f-906d-cd2baf65722a`; the dated maturity plan was recorded through
`architecture.maturity_plan` on the ARCH-PRELIM project
`01a29281-ea0a-765f-8ef6-2b5f0d015b7e` against that baseline, returning four milestone
`wbs_node` ids. Read-back 2026-12-29: `architecture_maturity` 9 rows in one group, four plan
milestones. The live-act records are under
`docs/evidence/architecture-buildout/arch-governance-reopen-2026-12-29/3154/`.

**Historical preparation (dated fact, 2026-12-28).** This record was prepared as a live repair
template — status prepared, live-pending — before the act; the preparation wrote nothing live.
The removal and the plan were executed on 2026-12-29.

## 1. Measured live baseline before the act (origin/design-pack-data@289b12db, 2026-11-19)

| assessment_id | stage | assessed_at | rows | scores |
|---|---|---|---|---|
| `01a1f2c2-3e8c-730f-906d-cd2baf65722a` | `under development (baseline 2026-11-19)` | 2026-11-19 | 9 | 3,3,3,2,2,2,2,2,1 |
| `01a1f2ca-fdf6-7698-b685-e1e94dd454be` | `under development (baseline 2026-11-19)` | 2026-11-19 | 9 | identical twin (removed 2026-12-29) |

The two groups shared stage, all nine dimension scores and date: they were duplicates rather
than distinguishable baselines (measured in
`docs/evidence/t9-live/duplicate-group-20261210T194219Z.json`). The snapshot reports each
assessment's `assessment_id`, `stage`, `assessed_at` and `evidence`; the retained baseline is
the one dated nine-dimension assessment `01a1f2c2-3e8c-730f-906d-cd2baf65722a`.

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

## 3. Executed live repair — 2026-12-29

1. **Duplicate twin removed.** Approval requested at gate `architecture.assessments_remove` →
   approval `01a2c1cc-f73b-7d38-b9e5-a58c51cb812c` (approved; decision `rule` under delegation
   `01a2757d-d272-74c5-ba5e-0c063c799f5b`, approver actor
   `01a1e8a7-8b23-76a9-9114-aafb95f7a545`). The executed input:

```json
{
  "assessment_id": "01a1f2ca-fdf6-7698-b685-e1e94dd454be",
  "reason": "ART.16 duplicate of the retained baseline 01a1f2c2-3e8c-730f-906d-cd2baf65722a"
}
```

   executed with `--approval-id 01a2c1cc-f73b-7d38-b9e5-a58c51cb812c` → `removed`
   `01a1f2ca-fdf6-7698-b685-e1e94dd454be`, `retained`
   `01a1f2c2-3e8c-730f-906d-cd2baf65722a`. Read-back (2026-12-29): `architecture_maturity` 9
   rows, one group — assessment `01a1f2c2-3e8c-730f-906d-cd2baf65722a`, stage
   `under development (baseline 2026-11-19)`, `owner_role` `architect`.

2. **Dated plan recorded.** `architecture.maturity_plan` on the ARCH-PRELIM project
   `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` against the retained baseline
   `01a1f2c2-3e8c-730f-906d-cd2baf65722a`, four dated milestones (the executed input is in
   `docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md`) → four
   `wbs_node` ids, kind `milestone`, positions 0–3, status `open`, each with
   `meta.assessment_id` = `01a1f2c2-3e8c-730f-906d-cd2baf65722a`:

   | position | date | wbs_node id |
   |---:|---|---|
   | 0 | 2026-11-19 | `01a2c1cd-5fb1-79f6-8e1d-254358b42f0e` |
   | 1 | 2026-12-19 | `01a2c1cd-5fcc-7ffe-926d-357548aef7ad` |
   | 2 | 2027-01-15 | `01a2c1cd-5fe7-7880-8172-631a6b7ce4d1` |
   | 3 | 2027-01-15 | `01a2c1cd-6001-7097-9c36-1768b4e61e17` |

## 4. What this claims and what it does not claim

- **Live claim (read-back 2026-12-29).** The duplicate assessment group was removed under
  approval `01a2c1cc-f73b-7d38-b9e5-a58c51cb812c`; `architecture_maturity` holds 9 rows in one
  group; the dated plan holds four milestone `wbs_node` rows; the after-act snapshot reports
  `maturity_rows 9`, one maturity group and `maturity_plan_count 4`.
- **No invented target score.** The dates are the model's adopted/review dates; the recorded
  Stage 1 / Stage 2 milestone strings carry "Board decision pending" — the Board decides the
  dated target scores.
- **Runtime tests pending.** The Rust tests covering ADMP2.3 are compile/runtime-pending at
  preflight; `scripts/ci/tests/t9_adm_phase_gate.sh ADMP2.3` verifies committed source/tests and
  this record only.
