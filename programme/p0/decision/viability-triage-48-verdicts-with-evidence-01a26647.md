---
document_id: "01a26647-bf6c-732a-8962-0f0264ef5433"
version: 1
title: "Viability triage — 48 verdicts with evidence"
project: "P0"
unit: "#511"
category: "decision"
published_at: "2026-12-11T18:15:47.912468+00:00"
---

# Viability triage — 48 verdicts with evidence

## Context

The rework mandate requires an evidence-based verdict per project before any lifecycle is re-run. The evidence is the frozen live snapshot `a33e656`, the repository at `fa03f2aa`, and the open issue queue on 2026-11-20. The seed's claimed status is not evidence; the live rows and the open queue are.

## Decision

Every project is `rework` except S06a, which is `fold`. No project is `close-by-decision`: a live surface, an open ready or claimed issue, or a declared-but-unpublished output makes a project rework by definition. The five proposed projects (T5, T6, T12, T15, T17) are rework via inception: artefacts and contract first, then normal delivery.

| Project | Status | Tranche | Verdict | Evidence |
|---|---|---:|---|---|
| DESIGN-PUBLISH | closed | 0 | rework | delivered capability/output on the live record; rework by the book |
| P0 | closed | 0 | rework | delivered capability/output on the live record; rework by the book |
| PLATFORM | active | 0 | rework | delivered capability/output on the live record; rework by the book |
| S00 | closed | 0 | rework | delivered capability/output on the live record; rework by the book |
| S01 | closed | 0 | rework | delivered capability/output on the live record; rework by the book |
| S02 | active | 1 | rework | delivered capability/output on the live record; rework by the book |
| S03 | closed | 2 | rework | delivered capability/output on the live record; rework by the book |
| S04 | active | 3 | rework | delivered capability/output on the live record; rework by the book |
| S05 | closed | 4 | rework | delivered capability/output on the live record; rework by the book |
| S06 | active | 5 | rework | delivered capability/output on the live record; rework by the book |
| S06a | archived | 6 | fold | superseded by S06b; the slice says nothing here is built |
| S06b | closed | 6 | rework | delivered capability/output on the live record; rework by the book |
| S06c | closed | 7 | rework | delivered capability/output on the live record; rework by the book |
| S06d | closed | 8 | rework | delivered capability/output on the live record; rework by the book |
| S07 | closed | 4 | rework | delivered capability/output on the live record; rework by the book |
| S08 | closed | 5 | rework | delivered capability/output on the live record; rework by the book |
| S09 | closed | 4 | rework | delivered capability/output on the live record; rework by the book |
| S10 | closed | 6 | rework | delivered capability/output on the live record; rework by the book |
| S11 | closed | 6 | rework | delivered capability/output on the live record; rework by the book |
| S12 | active | 10 | rework | delivered capability/output on the live record; rework by the book |
| S13 | active | 8 | rework | delivered capability/output on the live record; rework by the book |
| S14 | active | 11 | rework | delivered capability/output on the live record; rework by the book |
| S15 | active | 7 | rework | delivered capability/output on the live record; rework by the book |
| S16 | closed | 7 | rework | delivered capability/output on the live record; rework by the book |
| S17 | active | 5 | rework | delivered capability/output on the live record; rework by the book |
| S18 | active | 9 | rework | delivered capability/output on the live record; rework by the book |
| S19 | active | 8 | rework | delivered capability/output on the live record; rework by the book |
| S20 | active | 9 | rework | delivered capability/output on the live record; rework by the book |
| S21 | active | 9 | rework | delivered capability/output on the live record; rework by the book |
| SPEC-V2 | closed | 0 | rework | delivered capability/output on the live record; rework by the book |
| T0 | closed | 0 | rework | delivered capability/output on the live record; rework by the book |
| T1 | closed | 1 | rework | delivered capability/output on the live record; rework by the book |
| T10 | closed | 4 | rework | delivered capability/output on the live record; rework by the book |
| T11 | active | 1 | rework | delivered capability/output on the live record; rework by the book |
| T12 | active | 13 | rework | proposed project; inception artefacts and contract before delivery |
| T13 | closed | 3 | rework | delivered capability/output on the live record; rework by the book |
| T14 | closed | 4 | rework | delivered capability/output on the live record; rework by the book |
| T15 | active | 12 | rework | proposed project; inception artefacts and contract before delivery |
| T16 | active | 4 | rework | delivered capability/output on the live record; rework by the book |
| T17 | active | 5 | rework | proposed project; inception artefacts and contract before delivery |
| T2 | closed | 2 | rework | delivered capability/output on the live record; rework by the book |
| T3 | closed | 3 | rework | delivered capability/output on the live record; rework by the book |
| T4 | closed | 4 | rework | delivered capability/output on the live record; rework by the book |
| T5 | active | 10 | rework | proposed project; inception artefacts and contract before delivery |
| T6 | active | 11 | rework | proposed project; inception artefacts and contract before delivery |
| T7 | active | 5 | rework | delivered capability/output on the live record; rework by the book |
| T8 | active | 11 | rework | delivered capability/output on the live record; rework by the book |
| T9 | closed | 4 | rework | delivered capability/output on the live record; rework by the book |

## Consequences

- Each verdict is written to the project's `meta.viability` through `projects.programme_meta`; the table above is the index, the live rows are the record.
- `projects.reopen` reads the verdict: only a closed project with `rework` may be reopened, citing the mandate's decision reference.
- S06a's fold is a supersession record under S06b's contract; its records are not dropped.

## Evidence

- `docs/design/data/programme.json` (live snapshot `a33e656`) and `docs/design/data/issues.json`.
- `seed/programme-definition.json` (tranche membership) and the per-project plans under `docs/plans/slices/`.
- The conformance register: 22 P0 / 131 P1 / 12 P2.
