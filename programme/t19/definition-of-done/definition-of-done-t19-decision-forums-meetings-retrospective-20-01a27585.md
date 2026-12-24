---
document_id: "01a27585-a49d-7594-b8f2-2a264faeaaf9"
version: 1
title: "Definition of done — T19 Decision forums (meetings) (retrospective, 2026-11-28)"
project: "T19"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:38:33.207178+00:00"
---

# Definition of done — T19 Decision forums (meetings) (retrospective, 2026-11-28)

## Acceptance criteria

The 16 criteria in the acceptance-criteria document (AC1–AC16), each carried by its named gate check in `acceptance/programme/T19.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project T19` exits 0 only when every one passes.

## Evidence at completion

The receipt `docs/evidence/rework/T19.json` at the rehearsal snapshot; `acceptance/programme/T19.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 15 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).

## Repo gate

The #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.

## Merge and closure

One PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. T19 Decision forums (meetings)'s own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #605 — T19-0: plan and programme artefacts for decision forums (meetings)
  - #606 — T19: decision forums — meetings as the decision forum
  - #650 — T19 close-out: the live gate, the closure review and the published programme record
- This document's published page: `docs/design/docs/output-01a22408-91d3-7793-9438-ff1b6de4aaf5.html`.
