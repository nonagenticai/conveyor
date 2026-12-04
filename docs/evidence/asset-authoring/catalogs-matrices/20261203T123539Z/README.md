# The document-backed family — catalogs and matrices, measured live

Unit: conveyor#1327 · branch `issue/1327-retrofit-sweep` · slice P40 (owner decision 2026-12-03)
Measured 2026-12-03 against the live record (operator path, tenant `nonagentic`).

## Method

The new instrument mode reads, in one pass:

- `architecture.artifacts_list` (the whole tenant, 819 rows) — every approved row;
- `architecture.profile_get` — the adopted standard's `artifact_requirements`
  (phase → plateau → type keys) and the standard's type rows (`id → key, artifact_kind`);
- `documents.list` (paginated) — every document's `status` and `published_at`.

A row belongs to the document-backed family when **its type's kind** is `catalog`, `matrix` or
`principles_catalog` and its type key is not one of the standard's diagram keys. The check asserts
every such row names a type the adopted standard carries (or one recorded in
`docs/plans/asset-authoring-exceptions.json`) and its document is an `active`, published document.

Command: `python3 -I scripts/model-artefacts.py --coverage --non-diagram --check`
(exit 0; the full inventory is `inventory.json`, the run log `check.log`).

## Result

`coverage non-diagram: 300 approved document-backed rows (catalog=239, matrix=59,
principles_catalog=2) across 51 projects; 0 anomalies.`

- **The backing these rows owe is a document, not a model.** The adopted profile names their
  types as mandatory (e.g. `stakeholder_map`, `requirements_catalog`, `data_entity_catalog`,
  `technology_standards`, `principles_catalog`) but the artefact kind carries no model meta; the
  document is the artefact. Every one of the 300 is a published, active document.
- **24 rows of six types sit outside the adopted profile** — P0's retrospective
  `architecture_requirement`, `architecture_change_request`, `compliance_review`,
  `implementation_migration_plan`, `candidate_solutions` and `gap_analysis` catalogues/matrices.
  They are recorded in `docs/plans/asset-authoring-exceptions.json` with their reason (document
  outputs, no model owed); the check refuses any future out-of-profile type that is not recorded.

## Discrepancies named (not repaired)

1. **The family is programme-wide, not 20 rows.** #1303's note ("20 other approved null-type rows
   on the four projects") counted the rows that unit touched. The live record carries **300**
   approved catalog/matrix/principles rows across 51 projects; the earlier 127-diagram/119-typed
   picture described the diagram half only.
2. **The row kind is not the test.** The model-backed capability-map rows carry catalogue/matrix
   **row kinds** (the coverage instrument documents the same trap). Classifying by the type id is
   what separates the 8 model-backed rows from the 300 document-backed ones; a kind-based filter
   would misclassify both ways.
3. **The profile's requirement map is `phase → plateau → [keys]`.** Flattening it is the only
   correct reading; a flat-list assumption (this instrument's first cut) found 34 spurious
   "unknown type" anomalies.
