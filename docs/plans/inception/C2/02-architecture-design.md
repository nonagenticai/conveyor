# C2 — Architecture design

Project: C2 — Data governance and management (the data maturity roadmap) · Track: maturity · Tranche: 15 · Plan: `docs/SPEC_V2.md` §12 C2
Baseline: 2026-12-15, measured at `main@cb09be41de` in `docs/plans/architecture/data-architecture-review.md` and `docs/plans/architecture/data-maturity-roadmap.md`.

- **Status:** draft
- **Version:** 1
- **Author / date:** conveyor programme session / 2026-12-15
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** C2 — Data governance and management · plan `docs/plans/maturity/C2-data-governance-and-management.md` · tranche 15
- **Rationale:** define the to-be architecture for data governance, lineage, master data and metadata management — the horizon map, the proposed rows and actions, acceptance and the artefact set.
- **Published document:** pending — this file is the draft body.
- **Contract:** pending
- **ADM phase / plateau:** Preliminary / HLD
- **Entries:** context and boundary; horizon and deliverable rows; aggregate/table/action rows; decisions; acceptance scenarios; artefact set.
- **Derivation / realization / reuse / dependency:** derived from SPEC_V2 §0.2, §10.1, §12 C2 and D87; realizes the data-management capability over the existing catalogue and ledgers; depends on T9 and T11, and on C1 for the improvement loop.
- **Links:** `docs/SPEC_V2.md` §0.2, §10.1, §12 C2; the project plan; the review and roadmap; sibling inception documents.

## Context and boundary

C2 sits over the record database, the external stores and the evidence ledgers. It owns no second
store and no second history:

```
catalogue (migrations → data-entities) → metadata (columns, glossary, annotations)
  → governance (owner, classification, retention, quality)   → lineage (recorded + declared edges)
  → master data (register, source-of-truth matrix, crosswalk) → maturity read model (rows)
```

The boundary is the full data scope of `data-architecture-review.md` §1: the record DB (239
tables, 13 contexts), the four external service stores (`apps/*`, 24 migration files / 88 tables),
`strata`, MinIO, the served record and design pack, and the execution references.

## Horizons and deliverables

| Horizon | Unit | Deliverable | Acceptance |
|---|---|---|---|
| H0 | #2781 | Metadata management: `data-entities/v2` column dictionary and glossary; annotations fields (owner, classification, retention, quality rule); declared lifecycle class; external-store inventory | a column without a definition is refused by `check-data-architecture.py --check`; a lifecycle class contradicting the columns is refused; a glossary duplicate is refused; a store missing its owner is refused |
| H1 | #2782 | Data governance: ownership, classification and retention rows; quality rules, read-time measures and incidents; governance gate | every catalogued table resolves to owner/class/retention or is refused; a retention class without an enforcing path is refused; a breached threshold records an incident; no stored metric |
| H1 | #2783 | Data lineage: end-to-end read model and provenance query; served-record and loose-reference links closed or named | for a document, output page, record page, card/run and strata pack the query returns the path with evidence or names the gap; an unrecorded edge is refused as speculation |
| H2 | #2784 | Master data: master entity register, source-of-truth matrix, cross-system identity crosswalk | every master entity resolves with one system of record; a duplicate unresolved identity is reported, never merged; no copy stored |
| H3 | owner decision | Data maturity read model, thresholds, incidents, C1 improvement link; external-store inventory in the catalogue | levels per dimension computed from rows; a breach opens an incident and a systemic breach links a kata |

H3 is proposed; it needs the owner decision noted in `data-maturity-roadmap.md` §8.

## Aggregate, table and action rows

**Reuse.** The record tables of `data-architecture-review.md` §2.1–§2.7; `document`,
`runner_artefact`, `record_snapshot`/`record_page`, `capability_knowledge`,
`knowledge_retrieval`, `work_package_memory`, `trace_link`, `revision`, `governance_body`,
`approval`, `decision`, `metric_threshold`, `project_register_item`, `kata`.

**Proposed rows (composition proof first; no migration until proven).**

| Row | Horizon | Purpose |
|---|---|---|
| `data-entities/v2` | H0 | table + column dictionary, glossary, authored annotations, declared lifecycle class |
| `data_glossary_term` | H0 | term, definition, owner, steward |
| `data_asset_ownership` | H1 | owner and steward per domain/table/column |
| `data_classification` | H1 | class + personal-data flag per table/column |
| `data_retention_policy` | H1 | retention class with enforcing path and evidence |
| `data_quality_rule` | H1 | rule, target, versioned threshold ref |
| `data_incident` | H1 | breach/defect record with owner and resolution |
| `master_entity` | H2 | canonical key, natural key, system of record, owner |
| `identity_crosswalk` | H2 | record ref <-> external identity with source and approval |

**Proposed actions (planned; no handler claimed).** `data.catalog_get|list`,
`data.glossary_get|list`, `data.ownership_set|list`, `data.classification_set|list`,
`data.retention_set|list`, `data.quality_rule_set|list|measure`, `data.incident_open|close|list`,
`data.lineage_query`, `data.master_list`, `data.crosswalk_get|set`, `data.maturity_read`.

## Decisions

- **D87 (owner, 2026-12-15):** C2 — Data governance and management is registered as a standing
  project in the maturity track at tranche 15, with plan
  `docs/plans/maturity/C2-data-governance-and-management.md`, the four data units #2781–#2784 and
  the application-surface unit #2796.
- **Reuse the catalogue and the ledgers** (AP-27…AP-33 of the review): metadata is data; lineage is a
  derived read model; governance is rows; master data once with a pinned crosswalk; lifecycle is
  declared and verified; dissemination is evidenced; external stores are in the inventory.
- **No second store, no second history** (D37; `data-architecture.md` §8).
- **Existing maturity instruments stay distinct:** `architecture_maturity` and `metrics.maturity`.

## Acceptance scenarios

The C2 project gate, verbatim from SPEC_V2 §12 C2:

> every catalogued table resolves to an owner, classification and retention class; every column
> has a definition; a lineage query returns the provenance path or names the missing edge; every
> roadmap unit is accepted through its own Gherkin scenarios

Each unit's own Gherkin scenarios and `Verify:` routes live in its issue (#2781–#2784, #2796).

## Artefact set

`docs/plans/maturity/C2-data-governance-and-management.md` (plan); this inception set
(`00-project-brief.md`, `01-inception-analysis.md`, `02-architecture-design.md`);
`docs/plans/architecture/data-architecture-review.md` and `data-maturity-roadmap.md` (the measured
review and the standing roadmap); `docs/design/architecture/data-architecture.md` (the Phase C
record); the dossier section in `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md`.
The typed record is `docs/architecture/c2/manifest.json` (ArchiMate solution concept, derived
logical data / business capability map, UML and BPMN determinations), authored and applied through
the governed model-artefacts path by #2796; the data entity catalogue
(`docs/design/architecture/data-entities.json`) stays the single owner of the data family, and the
existing programme artefacts (the capability model C-07, the ArchiMate data entity catalogue, the
derived UML `logical_data` form, the BPMN delivery process and the units' BDD scenarios) are the
ones C2 relates to.

## Not claimed

No unit is built; no migration or action is added by this design; no external appraisal or
certification is claimed; no benefit profile or tranche authorisation is created.
