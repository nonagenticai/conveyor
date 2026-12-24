---
document_id: "01a275aa-6e41-767a-957f-2dac4ba4dab2"
version: 1
title: "S04 — Project registers"
project: "S04"
unit: "S04"
category: "project-registers"
published_at: "2026-12-14T17:50:50.067156+00:00"
---

# S04 — Project registers

## Risks

Carried on the programme register; S04's live risks are the shared build target (R5) and the served-spec drift (a lock failure), both reviewed at the tranche cadence. The project-scoped register holds no project-level risk rows of its own: the two live risks named here — R5, the shared build target, and served-spec drift, a lock failure — are tracked on the programme register and reviewed at the tranche cadence.

## Issues

The legacy type-less artefact rows are a data-quality finding recorded for the repository; the close uses the typed rows. This is the single issue recorded for S04: the legacy type-less artefact rows are treated as a repository data-quality finding, and the close relies on the typed rows rather than on the legacy type-less rows.

## Assumptions

The lock is regenerated only from a clean build; the preflight is the compile verdict. Two assumptions are recorded for S04: the served-spec lock is regenerated only from a clean build, and the preflight is treated as the compile verdict.

## Dependencies

S02, S03; tranche 3; the action registry's consumers. S04 depends on S02 and S03, sits in tranche 3, and names the action registry's consumers among its dependencies as recorded in the live register. That dependency list is recorded in full as the live register states it for S04.

## Benefits

B4 and B6; both deliverables credited at the tranche-3 demo (`01a2054b-578c…`, `01a2054b-57f5…`). The two benefit links recorded for S04 are B4 and B6, and both deliverables are credited at the tranche-3 demo under the identifiers `01a2054b-578c…` and `01a2054b-57f5…` as the record carries them.

## Changes

`01a2054b-3f86…` — accept the deliverables with evidence (approved). The single change recorded for S04 is `01a2054b-3f86…`, which accepts the deliverables with evidence, and its recorded status is approved.
