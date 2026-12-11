---
document: merqi/M2-procedure-conversion-design
version: 1
status: draft
project: M2
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M2 — procedure, process and knowledge conversion design

## 1. Authority

D2 (owner, 2026-12-04): every w2v analysis or content job is a conveyor project or work package; the
orchestrator's production definitions convert to database-resident conveyor **procedures**,
**knowledge** and other artefacts — no orchestrator service, scheduler or Studio SPA. The measured
input is `docs/plans/merqi/M1/procedure-inventory.md` (17 project types, 140 stage rows, 5 presets,
21 prompt templates), partitioned by `capability-map.md`. The owner's 2026-12-10 direction adds that
the six predecessor microservices' process content converts as processes/procedures, and that
orchestration maps onto the existing fabric primitives.

The destination primitives exist and are not redesigned here:

| Primitive | Actions | Shape (measured at `main@2d21f4d61a`) |
|---|---|---|
| project type | `seed/catalogue.json` `project_type` rows; `projects.create` resolves a code | the type row selects the process and its phase list |
| process | `processes.create|get|list|update|publish|retire`, `process_runs.start` | `ProcessCreateIn {key, title, description, card_type_code, steps: [StepIn]}`; publish is version-guarded |
| procedure | `procedures.create|get|list|update|publish|retire` | `ProcedureCreateIn {key, title, description, definition_of_ready, definition_of_done, acceptance_criteria, inspection, outputs}`; `publish` refuses a draft with no judge |
| knowledge | `knowledge.query` over capability-bound packs (the S15 retrieval path) | a capability binds packs; a pack holds leaves; the compile carries the retrieved content |
| run | `runs.create|start|finish|cancel|nudge|list|get`, `process_runs.start` | the run ledger and the process execution |

## 2. The conversion rule (one row per M1 definition)

| M1 row set | Count | Row class | Key convention |
|---|---|---|---|
| project types (PR-P01–PR-P17) | 17 | project-type catalogue row + a `processes.*` row whose steps are the phase order | `merqi.<type>` for the process; the type code equals the blueprint key |
| stage/step rows (PR-P18–PR-P157) | 140 | `procedures.*` row; a pure direction/selection/planning stage with no action call is a knowledge row instead | `merqi.<type>.<stage>` |
| presets (PR-P158–PR-P162) | 5 | knowledge row (capability-bound pack leaf) | `merqi.preset.<name>` |
| prompt templates (PR-P163–PR-P183) | 21 | knowledge row (capability-bound pack leaf) | `merqi.template.<path-with-dots>` |

Every row carries the M1 evidence: the source stage definition, its ordered position in the
project type, the action it calls (where one is cited) and its measured parameters. A stage row
names **the same registered action** the M1 conversion target names; where M1 names a procedure
that calls an action, the procedure body carries that call. No row invents an action: a stage whose
action is unregistered is refused at composition, not silently dropped.

## 3. The procedure row body

A stage procedure is a `procedures.create` draft whose members map to the M1 row:

| Procedure member | Source |
|---|---|
| `key` | `merqi.<type>.<stage>` |
| `title` | the stage name and project type |
| `description` | one sentence from the M1 stage definition |
| `definition_of_ready` | the stage's declared inputs (the previous phase's outputs; the tenant's documents) |
| `definition_of_done` | the stage's declared outputs (the action's output schema; the stored document) |
| `acceptance_criteria` | the action's declared gates plus the stage's own checks |
| `inspection` | the judge: `checker` for a deterministic stage, `eval`/`laya` for a generative one |
| `outputs` | the action's output shape and the document it stores |

`procedures.publish` validates the judge contract and retires the key's previous published version;
a change is a new draft under the same key, never an edit of a published row. The stage's parameters
live in `outputs`/`definition_of_ready` as typed JSON; the exact keys are settled at build against
the action's schema.

## 4. Project type → process → procedure

A project type is one published process row whose `steps` are the M1 phase order. A step names the
stage procedure key it runs; a step with no action (direction, selection, planning) names a
knowledge key instead. `process_runs.start` executes the steps in order; the run ledger records
each step's input, output and verdict (the existing process run trace).

The 16 committed blueprints (`crates/produce/blueprints/`, `BLUEPRINT_JSON`) remain the
**measurement source**: the manifest test asserts every phase names a registered action, and the
process row's steps must be derived from the same phase list. A blueprint phase and a process step
that disagree is a defect the manifest or the procedure-row test reds.

## 5. Knowledge rows

The 5 presets and 21 templates become capability-bound knowledge pack leaves, retrieved through
`knowledge.query` and carried into the compile (the S15 path). The pack identity and the leaf
content are the knowledge row; a template in a repository file is out of contract (D2). The exact
capability binding and the pack seed path are settled at build (the M5T tool estate already uses the
capability binding); the conversion test asserts all 26 rows are retrievable and that no template
remains a repository-only file.

## 6. The six predecessor microservices

| Predecessor | Process row | Steps (procedure keys) |
|---|---|---|
| analyzer | `merqi.process.analyzer` | the analysis stage procedures over `analyse.*` |
| brand | `merqi.process.brand` | the brand extraction and scoring procedures over `analyse.brand` |
| critique | `merqi.process.critique` | the assessment procedures over `analyse.assess` |
| review | `merqi.process.review` | the review and QC procedures over `review.*` and `produce.qc` |
| narrative | `merqi.process.narrative` | the storyline and narration procedures over `produce.script`/`produce.storyboard` |
| script | `merqi.process.script` | the script generation and repair procedures over `produce.script` |

No predecessor repository, schema, service or Python library is carried. A function with no
remaining consumer is a knowledge row or is declared out with a reason in the build unit.

## 7. Order and ownership

1. project types and the process rows (the catalogue seed first, so a project can name a type);
2. stage procedures per family (video, audit, design, app_review), in the capability-map order;
3. presets and templates as knowledge rows;
4. the six predecessor processes last, because their steps depend on 1–3.

The fabric-procedures unit owns 1–4; the produce/analysis units own the action behavior the rows
call; the fabric-run unit owns the execution of the rows. The coverage instrument is
`python3 -I scripts/ci/check-m2-coverage.py` (183 rows, one owner and one destination each).

## 8. Refusals the design fixes

- A published procedure without a judge is refused (the existing publish gate).
- A process step naming an unregistered action or procedure is refused at composition.
- A project type not in the catalogue is refused by `projects.create`.
- A template or preset read from a repository file is out of contract; the knowledge row is the
  only source.
- No second scheduler, run store or procedure store is introduced.
