---
document_id: "01a2758b-e363-7486-94a9-02c6116af7ff"
version: 1
title: "Definition of done — T9 TOGAF ADM capability (retrospective, 2026-11-28)"
project: "T9"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:39:41.585268+00:00"
---

# Definition of done — T9 TOGAF ADM capability (retrospective, 2026-11-28)

## Acceptance criteria

The 16 criteria in the acceptance-criteria document (AC1–AC16), each carried by its named gate check in `acceptance/programme/T9.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T9` exits 0 only when every one passes.

## Evidence at completion

The receipt `docs/evidence/rework/T9.json` at the rehearsal snapshot; `acceptance/programme/T9.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 47 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).

## Repo gate

The #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.

## Merge and closure

One PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T9 TOGAF ADM capability's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #81 — T9 — the TOGAF ADM capability: artefacts, phases, contracts, compliance and governance
  - #503 — programme: the seed records tranche 1 as authorised after the continue review
  - #831 — T4/T9/T10: the tranche-4 P0 residuals — six code findings and the two missing reviews
  - #1090 — architecture: seed the Phase C artefact set and refuse empty diagrams
  - #1101 — skills: ArchiMate, UML and BPMN modelling artefacts
  - … and 6 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22416-b279-748a-9616-573a86a2f540.html`.
