---
document_id: "01a2758a-b751-7561-b700-782844294f7d"
version: 1
title: "Definition of done — S05 Board (retrospective, 2026-11-28)"
project: "S05"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:34:15.349174+00:00"
---

# Definition of done — S05 Board (retrospective, 2026-11-28)

## Acceptance criteria

The 14 criteria in the acceptance-criteria document (AC1–AC14), each carried by its named gate check in `acceptance/programme/S05.toml`; the 15 `gate_checks` are the executable set, and `verify-project.py --project S05` exits 0 only when every one passes.

## Evidence at completion

The receipt `docs/evidence/rework/S05.json` at the rehearsal snapshot; `acceptance/programme/S05.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 13 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).

## Repo gate

The #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.

## Merge and closure

One PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. S05 Board's own state is `active` per its instrument: it stays active because its gate has not executed; the rework records the record set and never claims a pass.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a223e7-d98b-719b-9765-643efc8232d4.html`.
