---
document_id: "01a27b00-9b23-7535-9397-0c0d619c78b2"
version: 1
title: "The programme's model record — what was chosen, what was built, and the gaps between"
project: "PLATFORM"
unit: "PLATFORM"
category: "architecture-analysis"
published_at: "2026-12-15T18:43:14.065755+00:00"
---

# The programme's model record — what was chosen, what was built, and the gaps between

Programme-wide synthesis · unit conveyor#1327 · measured 2026-12-03 against the live record
(tenant `nonagentic`) and the committed register `docs/plans/asset-authoring.md`.

Every finding below cites a model or artefact id, a register row, or a design section. The
per-project matrix is in the register; this document reads it against the live record.

## Current state

**The diagram record is complete.** The completion gate
(`python3 -I scripts/model-artefacts.py --coverage --complete`) exits 0: **119 approved diagram
rows are model-backed, evidenced and verified live; 0 are outstanding; 0 legacy null-type rows
remain; 51 projects carry a recorded UML/BPMN determination** (0 missing; S06a, archived with no
approved rows, is the one named exception, and 2 approved rows belong to no project). At this
lane's start the same gate failed on 74 outstanding rows and 48 missing determinations.

**The document-backed record is complete too.** The new
`--coverage --non-diagram --check` reads every approved catalogue, matrix and principles row and
asserts its type against the adopted standard's `artifact_requirements` and its document's
publication: **300 approved document-backed rows (catalog=239, matrix=59, principles_catalog=2)
across 51 projects, 0 anomalies**. The adopted standard names their types as mandatory but owes a
document, not a model; every one is a published, active document.

**What was built where.** 34 projects were authored and applied on this lane (S02–S04, S06b–S06d,
S07–S13, S16, S20, SPEC-V2, T0, T1, T10–T16, T19, T2–T9), each with `--verify` OK for every key,
a second apply `writes=0`, and its diagram renders published; P0 (#1321) and S00/S01 preceded it.
Ten of them name a role-executed process of their own and carry a published `process_flow`
artefact (S13, S20, T3, T5, T6, T10, T12, T15, T16 and SPEC-V2's three cited delivery processes).

**The record half that is not a model.** P0's retrospective unit authored six catalogue/matrix
types the adopted profile does not name (`architecture_requirement`,
`architecture_change_request`, `compliance_review`, `implementation_migration_plan`,
`candidate_solutions`, `gap_analysis` — 24 rows). They are document-backed and published; the
check records them in `docs/plans/asset-authoring-exceptions.json` rather than accepting them
silently.

## Options considered

**One lane versus one unit per project.** 34 projects × one issue/branch/PR each would have cost
34 CI runs and 34 merges for one programme-wide record repair. The owner chose one issue
(#1327), one branch and one PR, with each project a verified slice (commit + evidence) on it.
The trade-off is a large PR; the per-slice live verification is what makes it safe, and the
per-project DoD rows in the issue carry each slice's proof.

**Sources first, then applies.** The owner chose to author every project's offline source first
(30 projects in waves of parallel agents, each `--check`-green by the parent), then run the live
applies serially. This front-loaded the reviewable design work and kept the ~5 s/act live
transport busy without authoring stalls. The cost — 30 sources unverified by a live apply — was
covered by the parent's own `--check` on every project and a fresh `validator-deep` audit before
the first apply; that audit found one real defect (SPEC-V2's required `notation.bpmn` had no
reason), now fixed, and one instrument gap (below).

**The catalogue/matrix family.** The owner added it to the lane's scope. The measurement showed
it is programme-wide (300 rows, not the ~20 earlier notes counted) and document-backed; the
options were to re-model them (not the standard's requirement), to record a determination
(named), or to ignore them (not the owner's ask). The check + the exceptions file is the recorded
middle.

**How a process artefact publishes.** Every source-backed `process_flow` stops at the human
`procedures.publish` gate. The option of a standing waiver was rejected: each process was
approved individually by the designated `conveyor-approver` under the owner's 2026-11-30
directive, with the approval id in its evidence.

## Risks

Each risk is a measured finding with the check that now holds it.

1. **The record drifts to prose when delivery outpaces authoring.** Measured: 74 approved diagram
   rows with no model and 48 missing determinations at the lane's start. The check is
   `--coverage --complete` (exit 0 required) and `--coverage --check` (the register matches the
   record); `docs/plans/asset-authoring.md` rows 1–52 are the live matrix.
2. **The published pack lags the live record.** The register's `backed` column follows the
   committed pack (2026-12-03T07:25:41Z); the live record ran ahead of it throughout the lane.
   The check is `--verify --project <K>` per project and the live `--coverage --live` read; the
   pack refresh is the separate pack lane, named in every evidence README.
3. **The byte-backed render was not publishable at all.** Every model-backed document created
   before #1352 (2026-12-03T07:53Z) stayed unpublished because the engine published text-bodied
   outputs only. The fix is #1352's document heal; this lane's `--publish-documents` run then
   published the 22 stored documents of S00–S09, and every later apply publishes in-line. The
   evidence addenda in `docs/evidence/asset-authoring/` name the change.
4. **A deployment rollout kills a running apply.** Measured twice on S10 (transport exit 137);
   a kill mid-view leaves a view partially placed, which the harness refuses to rebuild silently.
   The check is `kubectl -n conveyor rollout status deploy/conveyor` and the pod age before a
   10–20 minute apply; the remedy is the gated `model_views.delete` (approval
   `01a23b1a-7a40-7ea6-81c5-bc14b21982d9`, evidence-waived, then the re-apply).
5. **The harness's own gates have gaps.** A required `notation` block without a `reason`
   false-greened `--check` (found by the independent audit; `scripts/model-artefacts.py` enforces
   a reason only when `required` is false — recorded here, not patched mid-lane); and
   `docs/design/scripts/check-docs.cjs` died with `ENOBUFS` once the tree passed ~9.6k tracked
   files (fixed in this lane, commit `e76018b5a`, with the measurement in the code comment).
6. **Out-of-profile types can enter the record.** P0's six extra catalogue types are recorded in
   `docs/plans/asset-authoring-exceptions.json`; `--coverage --non-diagram --check` refuses any
   future out-of-profile type that is not recorded.
7. **Named structural exceptions stay exceptions.** S06a (archived, no approved rows), the 2
   project-less rows, and the 24 out-of-profile P0 rows are named in the register, the
   exceptions file and this document — never silently dropped.

## Dependency map

- **The record depends on the operator transport.** Every live act goes through
  `scripts/programme-record.py` (ssh → `kubectl exec deploy/conveyor -- conveyor admin action
  invoke`); a deployment rollout invalidates an in-flight batch, so a apply must start inside a
  stable rollout window (risk 4).
- **The register depends on the harness, and the harness on the standard.** `--coverage` reads
  the deployed standard's profile (`architecture.profile_get`) and the pack; a standard change
  re-shapes the register, so the harness and the standard must be read together at any boundary.
- **The process artefacts depend on two human gates.** `procedures.review_source` (the designated
  seat) and `procedures.publish` (the human publication gate) — 10 projects' process_flow
  artefacts each carry their approval id in evidence.
- **The published pack depends on the pack lane.** The register's `backed` column, the served
  standards and the output pages follow the committed pack, not the live record; this lane's
  publications appear there only at the pack refresh.
- **The analysis page depends on this document and the register.** It is generated from the
  coverage data (`--coverage --report --format html`) and links back here.

## Decisions

- The owner's 2026-12-03 decisions — one lane/one PR, sources first, the catalogue/matrix
  addition, the document + analysis page, findings filed after merge — are the frame this
  document reports against.
- Every process_flow publication is a recorded approval, never a waiver.
- No platform fix rides this lane except the two instrument gaps it measured (the check-docs
  buffer, and the non-diagram mode it needed); every other finding becomes an issue after merge.

## Artefacts

- The register: `docs/plans/asset-authoring.md` (119 satisfied rows, 51 determinations).
- The exceptions: `docs/plans/asset-authoring-exceptions.json` (six P0 types, 24 rows).
- The evidence: `docs/evidence/asset-authoring/<project>/<UTC>/README.md` per project, and
  `docs/evidence/asset-authoring/catalogs-matrices/20261203T123539Z/` for the document-backed
  family.
- The analysis page: `docs/design/output-retrofit-analysis.html`, generated by
  `python3 -I scripts/model-artefacts.py --coverage --report --format html`.
- The instrument: `scripts/model-artefacts.py` (`--coverage --complete`, `--coverage --live`,
  `--coverage --non-diagram`, `--publish-documents`).
