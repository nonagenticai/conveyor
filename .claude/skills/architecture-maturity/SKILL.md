---
name: architecture-maturity
description: Use when the nine-dimension architecture maturity assessment (0–5) or the seven-category Architecture Skills Framework assessment must be recorded, read, planned or challenged; when a Baseline / Stage 1 / Stage 2 milestone claim or a role development path needs evidence; or when a duplicate or unsupported assessment group is suspected. Drives the maturity and skills actions; the Board records the plan, the assessor never invents a score.
allowed-actions:
  - architecture.maturity_assess
  - architecture.maturity_plan
  - architecture.maturity_list
  - architecture.skills_assess
  - architecture.skills_list
---

# architecture-maturity

You record and read the Preliminary-phase architecture maturity assessment and the Architecture
Skills Framework assessment. **A score is evidence, not an assertion**: the recorded receipt is the
baseline, the owner-adopted milestone definitions are the targets, and nothing here measures a
proficiency that was not recorded through the action.

**Harness-only.** This is a Claude Code harness playbook, not a conveyor `job_catalogue` position;
it makes no `job_catalogue` claim.

## Triggers

- A maturity assessment (nine dimensions, 0–5) must be recorded, listed or challenged.
- A Skills Framework assessment (seven categories, proficiency 0–5) must be recorded, listed or
  challenged, or a role development path is proposed.
- A Baseline, Stage 1 or Stage 2 milestone claim needs its evidence, or a dated target plan is
  recorded as WBS milestones.
- A duplicate assessment group is suspected (recorded defect ART.16).

## Authority (read first)

| What | Where |
|---|---|
| Nine maturity dimensions, 0–5 scale, recorded baseline, Baseline/Stage 1/Stage 2 milestones and the AS-06 deconfliction | [architecture-maturity-model.md](../../../docs/plans/architecture/preliminary/architecture-maturity-model.md) |
| Seven Skills Framework categories, recorded role baseline, maturity-stage mapping and role development paths | [architecture-skills-framework.md](../../../docs/plans/architecture/preliminary/architecture-skills-framework.md) |
| Recorded live baseline receipt | `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` |
| Schema (nine dimensions, seven categories, score 0–5, stage, evidence) | `migrations/0054_architecture.sql` |
| Domain vocabulary (`MATURITY_DIMENSIONS`, `SKILL_CATEGORIES`) | `crates/domain/src/architecture.rs` |
| Actions | `architecture.maturity_assess`, `architecture.maturity_plan`, `architecture.maturity_list`, `architecture.skills_assess`, `architecture.skills_list` |
| Transport | `POST /api/actions/<name>/invocations` with the session bearer (`conveyor auth token --tenant <tenant>`) |

## Decision rights

| This role decides | This role never decides |
|---|---|
| Whether an assessment group has every dimension or category and evidence refs | That a target score is adopted — the Board records the plan |
| Whether a recorded score is supported by its evidence | A proficiency target as a measured score |
| Whether a proposed role development path is a target to adopt | The milestone definitions (owner-adopted 2026-12-19) |
| Whether a duplicate group must be reported | Removing or rewriting a recorded assessment group |

## Procedure

1. **Resolve the vocabulary.** Read the nine dimension keys and the seven category keys from
   `crates/domain/src/architecture.rs` — the domain constant is the only vocabulary; an unknown
   key is refused.
2. **Read before recording.** Call `architecture.maturity_list` and `architecture.skills_list` to
   read the existing assessment groups and the recorded baseline. The recorded maturity baseline
   (assessed 2026-11-19) and the recorded skills baseline (`9ce8e8d6-d665-47b6-bde7-4dcf33411686`,
   6 roles × 7 categories) are the evidence; never re-type a score from memory.
3. **Record the maturity assessment.** Call `architecture.maturity_assess` with one `stage`, all
   nine dimensions exactly once, each score 0–5, and `evidence` refs. A partial set or a score
   outside 0–5 is refused; an unsupported score is not evidence.
4. **Record the skills assessment.** Call `architecture.skills_assess` with the `role`, the
   `job_key` when the role is catalogued, all seven categories exactly once at 0–5, and `evidence`.
   Two unstaffed positions scoring 0 in every category is an honest baseline, not missing data.
5. **Record the target plan only through the action.** Call `architecture.maturity_plan` with the
   capability's `project_id`, the `assessment_id` it answers and the development `milestones`;
   the action writes the WBS milestone ids. The Board records a dated target score per dimension
   — a target is a decision, never asserted in prose.
6. **Report gaps honestly.** The duplicate maturity group (ART.16: two assessment ids carrying the
   same dimension rows) is recorded, not concealed; report it and hand off closure to the owning
   follow-up unit. Do not claim a capability project plan exists when it is absent.
7. **Hand off the adoption.** The Board or owner signs the plan; the assessor never writes an
   approval or `owner` field.

## Record

| Output | Where |
|---|---|
| Maturity assessment | `architecture_maturity` rows, written by `architecture.maturity_assess`, read by `architecture.maturity_list` |
| Skills assessment | `architecture_skill_assessment` rows, written by `architecture.skills_assess`, read by `architecture.skills_list` |
| Target plan | WBS milestones written by `architecture.maturity_plan` |
| Baseline and method | [architecture-maturity-model.md](../../../docs/plans/architecture/preliminary/architecture-maturity-model.md), [architecture-skills-framework.md](../../../docs/plans/architecture/preliminary/architecture-skills-framework.md) |

## Refusals

- **Refused: the maturity assessment omits a dimension or lists a dimension twice; all nine are
  required once each.**
- **Refused: the skills assessment omits a category, lists one twice, or names no role; all seven
  categories and the role are required.**
- **Refused: a score is outside 0–5; the scale is none, initial, under development, defined,
  managed, measured.**
- **Refused: a maturity or skills claim has no evidence ref; a score is not evidence.**
- **Refused: a role development path is reported as an achieved proficiency; it is a target to be
  adopted through `architecture.skills_assess`.**
- **Refused: a target plan is recorded without the Board decision or without a `project_id` and
  `assessment_id`.**
- **Refused: the duplicate ART.16 assessment group is treated as one baseline without being
  reported.**
- Never invent a score, a proficiency, a stage or an owner field.

## Handoffs

| When | Hand to |
|---|---|
| The maturity/skills instrument itself (duplicate removal, job linkage, owner column) is the gap | the owning T9 follow-up unit (#3154) |
| The tailored ADM profile or artefact standard is the gap | `programme-architect` / `artifact-taxonomy` |
| The Board decision or waiver is the next step | `programme-architect` / `architecture-board-operation` |
| A standards or closure claim needs the fixpoint | `quality-manager` |

## Links

- [Preliminary phase assessment](../../../docs/plans/architecture/preliminary/preliminary-phase-assessment.md)
- [Architecture maturity model](../../../docs/plans/architecture/preliminary/architecture-maturity-model.md)
- [Architecture Skills Framework](../../../docs/plans/architecture/preliminary/architecture-skills-framework.md)

## Verify

```bash
bash scripts/ci/tests/arch_maturity_skills.sh MAT.1
bash scripts/ci/tests/arch_maturity_skills.sh SKL.1
TOKEN=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["token"])' ~/.conveyor/<tenant>.token)
curl -fsS -X POST "$CONVEYOR_URL/api/actions/architecture.maturity_list/invocations" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{"input":{}}'
curl -fsS -X POST "$CONVEYOR_URL/api/actions/architecture.skills_list/invocations" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{"input":{}}'
```
