---
document_id: "01a2758b-4e6d-7139-ad52-77561b882490"
version: 1
title: "Definition of done — T4 Kanban coach (retrospective, 2026-11-28)"
project: "T4"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:39:05.656982+00:00"
---

# Definition of done — T4 Kanban coach (retrospective, 2026-11-28)

## Acceptance criteria

The 17 criteria in the acceptance-criteria document (AC1–AC17), each carried by its named gate check in `acceptance/programme/T4.toml`; the 18 `gate_checks` are the executable set, and `verify-project.py --project T4` exits 0 only when every one passes.

## Evidence at completion

The receipt `docs/evidence/rework/T4.json` at the rehearsal snapshot; `acceptance/programme/T4.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 13 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).

## Repo gate

The #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.

## Merge and closure

One PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T4 Kanban coach's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #75 — T4 — Kanban coach
  - #179 — engine: err.card must not coach a coach — cap the recursion and skip closed projects
  - #831 — T4/T9/T10: the tranche-4 P0 residuals — six code findings and the two missing reviews
  - #1339 — record: S05 — the 2 open rework packages as one project work package
  - #1343 — record: T18 — the 2 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a2240f-818f-7126-8e2d-1e9af30feef4.html`.
