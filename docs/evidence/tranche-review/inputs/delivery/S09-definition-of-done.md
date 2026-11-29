# Definition of done — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display (retrospective, 2026-11-28)

## Acceptance criteria

The 16 criteria in the acceptance-criteria document (AC1–AC16), each carried by its named gate check in `acceptance/programme/S09.toml`; the 17 `gate_checks` are the executable set, and `verify-project.py --project S09` exits 0 only when every one passes.

## Evidence at completion

The receipt `docs/evidence/rework/S09.json` at the rehearsal snapshot; `acceptance/programme/S09.toml`; the live row read back after the factory run; and the audit at the same snapshot showing the 13 packages cleared. The live documents published by the run are the artefact set itself (four BDD, four TOGAF, the index and the closure review where the project closes).

## Repo gate

The #854 lane's preflight is the compile and lint verdict; the PR's `ci` is the final gate when the whole tranche is green. Locally `git diff --check` is clean, the content checker exits 0 at the pinned snapshot, and `build-docs --check`, `check-docs.cjs`, `check-data.cjs` and `check-standards.cjs` are 0.

## Merge and closure

One PR on `issue/854-tranche-4` closes #854 when all ten members, the two code findings and the review are green. S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display's own state is `closed` per its instrument: it is re-closed through the close gate on the record this pack publishes.
